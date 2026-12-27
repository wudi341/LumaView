use super::{
    Viewer,
    loader::{PendingPhoto, viewport},
    preload::Paging,
    watch::Watch,
};
use crate::preferences::Preferences;
use gpui::{Context, PathPromptOptions, Window};

use lumaview::{
    catalog::{Catalog, Step},
    transform::Transform,
};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};

enum Scan {
    File(PathBuf, PendingPhoto),
    Progress(usize),
    Complete(std::io::Result<Catalog>, Option<Box<Watch>>),
}

/// The receiver owns every result for one open operation. Replacing it
/// cancels delivery of the old catalog, watcher and first-image task.
pub(crate) struct Opening(async_channel::Receiver<Scan>);

impl Opening {
    pub(crate) fn start(path: PathBuf, pixels: [u32; 2], cx: &gpui::App) -> Self {
        let (send, receive) = async_channel::bounded(4);
        let requested = Preferences::history_request(cx);
        let executor = cx.background_executor().clone();
        executor
            .clone()
            .spawn(async move {
                let path = std::path::absolute(&path).unwrap_or(path);
                let folder = path.is_dir();
                let first = |path: &Path| {
                    let photo = PendingPhoto::start(path.to_owned(), pixels, &executor, requested);
                    Scan::File(path.to_owned(), photo)
                };
                if !folder && send.send(first(&path)).await.is_err() {
                    return;
                }
                let dir = if folder {
                    &path
                } else {
                    path.parent().unwrap_or(Path::new("."))
                };
                let watch = Watch::new(dir).ok();
                let catalog = Catalog::scan(dir, (!folder).then_some(path.as_path()), |count| {
                    if folder {
                        let _ = send.try_send(Scan::Progress(count));
                    }
                    !send.is_closed()
                });
                if folder
                    && let Ok(list) = &catalog
                    && let Some(path) = list.current()
                    && send.send(first(path)).await.is_err()
                {
                    return;
                }
                let _ = send.send(Scan::Complete(catalog, watch)).await;
            })
            .detach();
        Self(receive)
    }
}

impl Viewer {
    pub(crate) fn open_group(
        &mut self,
        paths: Vec<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut items = paths.into_iter().take(crate::MAX_OPEN);
        if let Some(path) = items.next() {
            self.open(path, window, cx);
            crate::open_windows(items, cx);
        }
    }

    pub fn open(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        self.begin(Opening::start(path, viewport(window), cx), window, cx);
    }

    pub(super) fn begin(&mut self, opening: Opening, window: &mut Window, cx: &mut Context<Self>) {
        // A newer open, including an OS file event, supersedes a pending dialog.
        self.jobs.picker = None;
        self.focus.focus(window, cx);
        self.accepted_file();
        self.clear_thumbnails(window, cx);
        self.slideshow = false;
        self.jobs.slide = None;
        self.popup = None;
        self.jobs.metadata = None;
        self.metadata = None;
        self.jobs.watch = None;
        self.jobs.load = None;
        self.jobs.warm = None;
        self.last_step = None;
        self.paging = Paging::Idle;
        self.backward = false;
        self.jobs.refine = None;
        self.jobs.transform = None;
        self.jobs.animation = None;
        self.resume_animation = false;
        self.path = None;
        self.catalog = Catalog::default();
        self.scanning = Some(0);
        self.error = None;
        self.clear_display(window, cx);
        window.set_window_title("LumaView");

        self.jobs.scan = None;
        let receive = opening.0;
        while let Ok(event) = receive.try_recv() {
            self.scanned(event, window, cx);
        }
        if self.scanning.is_some() {
            self.jobs.scan = Some(cx.spawn_in(window, async move |view, cx| {
                while let Ok(event) = receive.recv().await {
                    if view
                        .update_in(cx, |this, window, cx| {
                            this.scanned(event, window, cx);
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            }));
        }
        // Avoid a flash of text and a glyph-atlas upload on fast opens.
        self.jobs.opening_label = None;
        if self.display.is_none() && (self.jobs.load.is_some() || self.scanning.is_some()) {
            let timer = cx.background_executor().timer(Duration::from_millis(150));
            self.jobs.opening_label = Some(cx.spawn(async move |view, cx| {
                timer.await;
                let _ = view.update(cx, |this, cx| {
                    this.jobs.opening_label = None;
                    cx.notify();
                });
            }));
        }
        cx.notify();
    }

    fn scanned(&mut self, event: Scan, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            Scan::File(path, photo) => self.select_file(path, photo, window, cx),
            Scan::Progress(count) => self.scanning = Some(count),
            Scan::Complete(result, watch) => {
                if let Some(watch) = watch {
                    self.watch(watch, window, cx);
                }
                self.scanning = None;
                match result {
                    Ok(catalog) => {
                        self.catalog = catalog;
                        if self.path.is_none() {
                            self.error = Some("No supported images in this folder".into());
                        }
                        self.title(window);
                        self.prefetch(window, cx);
                        self.refresh_thumbnails(window, cx);
                    }
                    Err(_) if self.path.is_none() => {
                        self.error = Some("Cannot read this folder".into())
                    }
                    Err(_) => {} // A readable file can live in an unlistable directory.
                }
            }
        }
        cx.notify();
    }

    pub(super) fn title(&self, window: &mut Window) {
        if let Some(path) = &self.path {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let count = if self.catalog.len() > 1 && !self.catalog.is_missing() {
                format!("  ({}/{})", self.catalog.index() + 1, self.catalog.len())
            } else {
                String::new()
            };
            window.set_window_title(&format!("{name}{count}  —  LumaView"));
        }
    }

    pub(super) fn clear_display(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(display) = self.display.take() {
            if let Some(detail) = display.detail {
                cx.drop_image(detail.pixels, Some(window));
            }
            cx.drop_image(display.pixels, Some(window));
        }
    }

    pub(super) fn step(&mut self, step: Step, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(index) = self.catalog.target(step, Preferences::get(cx).wrap)
            && let Some(path) = self.catalog.select(index)
        {
            let backward = matches!(step, Step::Previous);
            let adjacent = matches!(step, Step::Previous | Step::Next);
            let now = std::time::Instant::now();
            let quick = self
                .last_step
                .is_some_and(|last| now - last < super::PAGING_INTERVAL);
            self.paging = self.paging.next(
                adjacent && self.backward == backward,
                quick,
                self.jobs
                    .warm
                    .as_ref()
                    .is_some_and(|warm| warm.can_resume(&path)),
            );
            self.last_step = adjacent.then_some(now);
            self.backward = backward;
            self.load_selection(path, Preferences::history_request(cx), window, cx);
        }
    }

    pub(super) fn load(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        // A thumbnail click or comparison starts a new sequence.
        self.paging = Paging::Idle;
        self.last_step = None;
        self.load_selection(path, Preferences::history_request(cx), window, cx);
    }

    /// A filesystem event is not a request to add a file to recent images.
    pub(super) fn reload_from_disk(
        &mut self,
        path: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.paging = Paging::Idle;
        self.last_step = None;
        self.load_selection(path, None, window, cx);
    }

    fn load_selection(
        &mut self,
        path: PathBuf,
        requested: Option<std::time::SystemTime>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let photo = self.prioritize(&path, window, cx, requested);
        self.select_file(path, photo, window, cx);
    }

    fn select_file(
        &mut self,
        path: PathBuf,
        photo: PendingPhoto,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The old texture remains on screen until finish_load. Repaint
        // immediately only if something else in the client area changes.
        let refresh = self.display.is_none()
            || self.controls
            || self.strip
            || self.info
            || self.reference.is_some()
            || self.error.is_some()
            || self.drag.is_some();
        self.focus.focus(window, cx);
        self.jobs.slide = None;
        self.jobs.thumbnails = None;
        self.jobs.metadata = None;
        self.metadata = None;
        self.path = Some(path);
        self.title(window);
        self.error = None;
        self.drag = None;
        self.jobs.transform = None;
        self.jobs.animation = None;
        self.resume_animation = false;
        self.transform = Transform::default();
        self.start_load(photo, window, cx);
        if self.jobs.load.is_some() {
            if refresh {
                cx.notify();
            } else {
                self.sync_menu(window, cx);
            }
        }
    }

    pub(super) fn play(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(display) = &self.display else { return };
        if display.pixels.frame_count() < 2 {
            return;
        }
        self.resume_animation = !window.is_visible();
        if self.resume_animation {
            return;
        }
        let mut delay = Duration::from(display.pixels.delay(display.frame));
        self.jobs.animation = Some(cx.spawn_in(window, async move |view, cx| {
            loop {
                let wait = if delay < Duration::from_millis(11) {
                    Duration::from_millis(100)
                } else {
                    delay
                };
                cx.background_executor().timer(wait).await;
                let Ok(Some(next)) = view.update_in(cx, |this, _, cx| {
                    this.advance_frame(true, cx);
                    let d = this.display.as_ref()?;
                    Some(Duration::from(d.pixels.delay(d.frame)))
                }) else {
                    break;
                };
                delay = next;
            }
        }));
    }

    pub(super) fn advance_frame(&mut self, forward: bool, cx: &mut Context<Self>) {
        if let Some(display) = &mut self.display {
            let n = display.pixels.frame_count();
            display.frame = (display.frame + if forward { 1 } else { n - 1 }) % n;
            cx.notify();
        }
    }
    pub(super) fn pick(&mut self, directory: bool, window: &mut Window, cx: &mut Context<Self>) {
        #[cfg(target_os = "linux")]
        use gpui::AppContext;
        if self.jobs.picker.is_some() {
            return;
        }
        let selection = cx.prompt_for_paths(PathPromptOptions {
            files: !directory,
            directories: directory,
            multiple: !directory && self.reference.is_none(),
            prompt: None,
        });
        self.jobs.picker = Some(cx.spawn_in(window, async move |view, cx| {
            let outcome = match selection.await {
                Ok(Ok(paths)) => Ok(paths.filter(|items| !items.is_empty())),
                #[cfg(target_os = "linux")]
                _ => cx
                    .background_spawn(async move { crate::platform::gtk_picker(directory) })
                    .await
                    .map(|path| path.map(|p| vec![p]))
                    .map_err(|_| ()),
                #[cfg(not(target_os = "linux"))]
                _ => Err(()),
            };
            let _ = view.update_in(cx, |viewer, window, cx| {
                viewer.jobs.picker = None;
                match outcome {
                    Ok(Some(files)) => viewer.open_group(files, window, cx),
                    Ok(None) => viewer.cancel_comparison_pick(window, cx),
                    Err(()) => {
                        viewer.cancel_comparison_pick(window, cx);
                        viewer.error =
                            Some("File dialog unavailable. Drop a local image here.".into());
                        cx.notify();
                    }
                }
            });
        }));
    }
}
