//! Native directory notifications. Coalesce bursts from editors that save
//! via a temporary file. On overflow, rebuild on a worker instead of polling.
use super::{Viewer, loader};
use gpui::{Context, Window, prelude::*};
use lumaview::catalog::{Catalog, is_candidate};
use notify::{RecursiveMode, Watcher};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

pub(super) struct Watch {
    _watcher: notify::RecommendedWatcher,
    dir: PathBuf,
    events: async_channel::Receiver<Vec<PathBuf>>,
    overflow: Arc<AtomicBool>,
}

enum Update {
    Changes(Vec<(PathBuf, bool)>),
    Replace {
        catalog: Catalog,
        untouched: Option<(PathBuf, loader::Stamp)>,
    },
}

impl Watch {
    pub(super) fn new(dir: &Path) -> notify::Result<Box<Self>> {
        let (send, events) = async_channel::bounded(128);
        let overflow = Arc::new(AtomicBool::new(false));
        let flag = overflow.clone();
        let mut watcher =
            notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
                let paths = match event {
                    Ok(e) if e.kind.is_access() => return,
                    Ok(e) if !e.need_rescan() && !e.paths.is_empty() && e.paths.len() <= 128 => {
                        e.paths
                    }
                    _ => {
                        flag.store(true, Ordering::Release);
                        Vec::new()
                    }
                };
                if send.try_send(paths).is_err() {
                    flag.store(true, Ordering::Release);
                }
            })?;
        watcher.watch(dir, RecursiveMode::NonRecursive)?;
        Ok(Box::new(Self {
            _watcher: watcher,
            dir: dir.into(),
            events,
            overflow,
        }))
    }
}

impl Viewer {
    pub(super) fn watch(&mut self, watch: Box<Watch>, window: &Window, cx: &mut Context<Self>) {
        self.jobs.watch = Some(cx.spawn_in(window, async move |view, cx| {
            // Keep the native subscription alive until the task is replaced.
            let watch = *watch;
            while let Ok(first) = watch.events.recv().await {
                cx.background_executor()
                    .timer(Duration::from_millis(110))
                    .await;
                let mut paths: HashSet<PathBuf> = first.into_iter().collect();
                for _ in 0..128 {
                    let Ok(more) = watch.events.try_recv() else {
                        break;
                    };
                    paths.extend(more);
                }
                let dir = watch.dir.clone();
                let full = watch.overflow.swap(false, Ordering::AcqRel)
                    || paths.len() > 128
                    || paths.contains(&dir);
                let Ok(selected) = view.read_with(cx, |this, _| this.path.clone()) else {
                    break;
                };
                let result = cx
                    .background_spawn(async move {
                        if full {
                            // Dropped events can hide file replacements anywhere in
                            // this folder. Preserve other windows' unrelated caches.
                            loader::invalidate_directory(&dir);
                            let catalog =
                                Catalog::scan(&dir, selected.as_deref(), |_| true).ok()?;
                            let untouched =
                                selected
                                    .filter(|path| !paths.contains(path))
                                    .and_then(|path| {
                                        Some((path.clone(), loader::Stamp::read(&path).ok()?))
                                    });
                            return Some(Update::Replace { catalog, untouched });
                        }
                        let changes: Vec<_> = paths
                            .into_iter()
                            .filter(|path| {
                                path.parent() == Some(&dir)
                                    && (is_candidate(path) || selected.as_ref() == Some(path))
                            })
                            .map(|path| {
                                loader::invalidate(&path);
                                let present = path.is_file();
                                (path, present)
                            })
                            .collect();
                        (!changes.is_empty()).then_some(Update::Changes(changes))
                    })
                    .await;
                let Some(result) = result else { continue };
                if view
                    .update_in(cx, |this, window, cx| {
                        this.clear_thumbnails(window, cx);
                        let old = this.path.as_deref();
                        let reload = match result {
                            Update::Changes(changes) => {
                                let touched = changes.iter().any(|(p, _)| Some(p.as_path()) == old);
                                this.catalog.apply(changes);
                                touched
                            }
                            Update::Replace {
                                mut catalog,
                                untouched,
                            } => {
                                if let Some(path) = old {
                                    if this.catalog.is_missing() {
                                        catalog.locate(path);
                                    } else {
                                        catalog.nearest(path);
                                    }
                                }
                                this.catalog = catalog;
                                // Keep 1:1, pan, rotation and animation state on an
                                // unrelated bulk import. Never trust an earlier scan
                                // if the user navigated while it was running.
                                !untouched.is_some_and(|(path, stamp)| {
                                    old == Some(path.as_path())
                                        && this.jobs.load.is_none()
                                        && this
                                            .display
                                            .as_ref()
                                            .is_some_and(|d| d.photo.stamp == Some(stamp))
                                })
                            }
                        };
                        match this.catalog.current() {
                            Some(path) if Some(path) != old || reload => {
                                this.reload_from_disk(path.to_owned(), window, cx)
                            }
                            Some(_) => {
                                this.title(window);
                                this.prefetch(window, cx);
                                this.refresh_thumbnails(window, cx);
                            }
                            None if this.catalog.is_missing() => {
                                this.title(window);
                                this.refresh_thumbnails(window, cx);
                            }
                            None => {
                                this.jobs.load = None;
                                this.jobs.warm = None;
                                this.jobs.animation = None;
                                this.jobs.refine = None;
                                this.jobs.transform = None;
                                this.jobs.slide = None;
                                this.jobs.metadata = None;
                                this.metadata = None;
                                this.slideshow = false;
                                this.resume_animation = false;
                                this.path = None;
                                this.clear_display(window, cx);
                                window.set_window_title("LumaView");
                                this.error = Some("No supported images in this folder".into());
                            }
                        }
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        }));
    }
}
