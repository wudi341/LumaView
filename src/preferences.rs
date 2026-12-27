//! Preferences are shared across GPUI windows. One writer coalesces bursts
//! of navigation and resize events and flushes the last state at shutdown.
use gpui::{App, Bounds, Global, Window, WindowBounds, point, px, size};
use lumaview::config::{Edits, Geometry, Settings};
use std::{
    sync::{Arc, mpsc},
    thread,
    time::{Duration, Instant, SystemTime},
};

type Snapshot = Arc<Settings>;
type Change = (Snapshot, Snapshot);
type QueuedChange = (Snapshot, Snapshot, SystemTime);

enum WriteReport {
    Saved(Option<Change>),
    Failed,
}

pub struct Preferences {
    settings: Snapshot,
    last_reset: Option<SystemTime>,
    writer: Option<mpsc::Sender<QueuedChange>>,
    worker: Option<thread::JoinHandle<()>>,
    failed: bool,
}

impl Global for Preferences {}

fn write_settings(
    path: &std::path::Path,
    edits: mpsc::Receiver<QueuedChange>,
    updates: async_channel::Sender<WriteReport>,
) {
    let mut pending = None;
    while let Ok((before, mut after, mut edited)) = edits.recv() {
        let changes = pending.get_or_insert_with(|| Edits::new(before));
        let start = Instant::now();
        loop {
            changes.record_at(after.clone(), edited);
            if start.elapsed() >= Duration::from_secs(2) {
                break;
            }
            let Ok((_, next, time)) = edits.recv_timeout(Duration::from_millis(220)) else {
                break;
            };
            after = next;
            edited = time;
        }
        let report = match changes.save(path) {
            Ok(merged) => {
                pending = None;
                WriteReport::Saved((merged != *after).then(|| (after, Arc::new(merged))))
            }
            Err(_) => WriteReport::Failed,
        };
        let _ = updates.try_send(report);
    }
}

impl Preferences {
    pub fn temporary(cx: &mut App) {
        cx.set_global(Self {
            last_reset: None,
            settings: Arc::new(Settings {
                history: false,
                restore_window: false,
                prefetch: false,
                ..Default::default()
            }),
            writer: None,
            worker: None,
            failed: false,
        });
    }

    pub fn install(cx: &mut App) {
        let path = Settings::file();
        let loaded = path.as_ref().and_then(|p| Settings::load(p).ok());
        let (tx, rx) = mpsc::channel();
        let (updates, reports) = async_channel::unbounded();
        let worker = path.filter(|_| loaded.is_some()).and_then(|path| {
            thread::Builder::new()
                .name("lumaview-settings".into())
                .spawn(move || write_settings(&path, rx, updates))
                .ok()
        });
        let failed = worker.is_none();
        let settings = loaded.unwrap_or_default();
        crate::viewer::cache_budget(settings.cache_mib);
        cx.set_global(Self {
            last_reset: None,
            settings: Arc::new(settings),
            writer: worker.as_ref().map(|_| tx),
            worker,
            failed,
        });
        cx.spawn(async move |cx| {
            while let Ok(report) = reports.recv().await {
                cx.update(|cx| {
                    // Notify the open settings panel immediately on failure
                    // and recovery, even if the values themselves did not change.
                    let failed = matches!(report, WriteReport::Failed);
                    if failed != Self::failed(cx) {
                        cx.global_mut::<Self>().failed = failed;
                    }
                    // Do not roll back edits made while the disk write was in flight.
                    if let WriteReport::Saved(Some((original, saved))) = report
                        && Arc::ptr_eq(&cx.global::<Self>().settings, &original)
                    {
                        if saved.cache_mib != original.cache_mib {
                            crate::viewer::cache_budget(saved.cache_mib);
                        }
                        cx.global_mut::<Self>().settings = saved;
                    }
                });
            }
        })
        .detach();
        cx.on_app_quit(|cx| {
            let prefs = cx.global_mut::<Self>();
            prefs.writer.take();
            if let Some(worker) = prefs.worker.take() {
                let _ = worker.join();
            }
            std::future::ready(())
        })
        .detach();
    }

    pub fn failed(cx: &App) -> bool {
        cx.global::<Self>().failed
    }

    pub fn get(cx: &App) -> &Settings {
        &cx.global::<Self>().settings
    }

    pub fn snapshot(cx: &App) -> Snapshot {
        cx.global::<Self>().settings.clone()
    }

    /// A recent-file or window-bounds update in another viewer must not
    /// invalidate every other canvas. Only an open menu shows actual paths.
    pub fn redraw_viewer(old: &Settings, new: &Settings, empty: bool, menu: bool) -> bool {
        old.theme != new.theme
            || old.language != new.language
            || old.wrap != new.wrap
            || old.checker != new.checker
            || old.shortcuts != new.shortcuts
            || (empty && old.recent.is_empty() != new.recent.is_empty())
            || (menu && old.recent != new.recent)
    }

    pub fn redraw_settings(old: &Settings, new: &Settings) -> bool {
        Self::redraw_viewer(old, new, true, false)
            || old.start_size != new.start_size
            || old.history != new.history
            || old.restore_window != new.restore_window
            || old.prefetch != new.prefetch
            || old.cache_mib != new.cache_mib
            || old.slideshow_secs != new.slideshow_secs
    }

    pub fn edit(cx: &mut App, edit: impl FnOnce(&mut Settings)) {
        Self::edit_at(cx, SystemTime::now(), edit);
    }

    pub fn history_request(cx: &App) -> Option<SystemTime> {
        Self::get(cx).history.then(SystemTime::now)
    }

    /// A slow file scan or decode can finish after the user cleared history.
    pub fn remember(cx: &mut App, path: &std::path::Path, requested: SystemTime) {
        let prefs = cx.global::<Self>();
        if prefs.settings.history && prefs.last_reset.is_none_or(|t| requested > t) {
            Self::edit_at(cx, requested, |settings| settings.remember(path));
        }
    }

    fn edit_at(cx: &mut App, edited: SystemTime, edit: impl FnOnce(&mut Settings)) {
        let settings = Self::get(cx);
        let mut next = settings.clone();
        edit(&mut next);
        next.normalize();
        if &next == settings {
            return;
        }
        if next.cache_mib != settings.cache_mib {
            crate::viewer::cache_budget(next.cache_mib);
        }
        let this = cx.global_mut::<Self>();
        let next = Arc::new(next);
        if next.history != this.settings.history
            || (next.recent.is_empty() && !this.settings.recent.is_empty())
        {
            this.last_reset = this.last_reset.max(Some(edited));
        }
        if let Some(tx) = &this.writer
            && tx
                .send((this.settings.clone(), next.clone(), edited))
                .is_err()
        {
            this.failed = true;
        }
        this.settings = next;
    }

    pub fn remember_bounds(window: &Window, cx: &mut App) {
        if !Self::get(cx).restore_window || !window.is_window_active() {
            return;
        }
        let bounds = window.window_bounds();
        if matches!(bounds, WindowBounds::Fullscreen(_)) {
            return;
        }
        let rect = bounds.get_bounds();
        let geometry = Geometry {
            x: f32::from(rect.origin.x).round() as i32,
            y: f32::from(rect.origin.y).round() as i32,
            width: rect.size.width.into(),
            height: rect.size.height.into(),
            maximized: matches!(bounds, WindowBounds::Maximized(_)),
            scale_milli: (window.scale_factor() * 1000.).round() as u32,
        };
        if geometry.width >= 380 && geometry.height >= 320 {
            Self::edit(cx, |settings| settings.window = Some(geometry));
        }
    }

    pub fn bounds(cx: &App, index: usize) -> WindowBounds {
        let prefs = Self::get(cx);
        if index == 0
            && prefs.restore_window
            && let Some(saved) = prefs.window
        {
            let origin = point(px(saved.x as f32), px(saved.y as f32));
            for display in cx.displays() {
                let area = display.bounds();
                let center =
                    origin + point(px(saved.width as f32 / 2.), px(saved.height as f32 / 2.));
                if !area.contains(&center) {
                    continue;
                }
                let w = px(saved.width as f32).min(area.size.width);
                let h = px(saved.height as f32).min((area.size.height - px(40.)).max(px(320.)));
                let x = origin
                    .x
                    .max(area.origin.x)
                    .min(area.origin.x + area.size.width - w);
                let y = origin
                    .y
                    .min(area.origin.y + area.size.height - h)
                    .max(area.origin.y + px(28.));
                let rect = Bounds::new(point(x, y), size(w, h));
                return if saved.maximized {
                    WindowBounds::Maximized(rect)
                } else {
                    WindowBounds::Windowed(rect)
                };
            }
        }
        let mut wanted = size(px(980.), px(680.));
        if let Some(display) = cx.primary_display() {
            let available = display.bounds().size;
            wanted.width = wanted.width.min(available.width);
            wanted.height = wanted
                .height
                .min((available.height - px(64.)).max(px(320.)));
        }
        let mut bounds = Bounds::centered(None, wanted, cx);
        if index > 0
            && let Some(display) = cx.primary_display()
        {
            let available = display.bounds().size;
            // Fan out around the center so that a batch stays reachable
            // even on a short laptop screen with very little vertical room.
            let step = index.div_ceil(2) % 9;
            let sign = if index.is_multiple_of(2) { -1. } else { 1. };
            let offset = |space: gpui::Pixels| {
                let margin = (f32::from(space) / 2.).max(0.);
                px(sign * (24. * step as f32).min(margin))
            };
            bounds.origin += point(
                offset(available.width - wanted.width),
                offset(available.height - wanted.height - px(64.)),
            );
        }
        WindowBounds::Windowed(bounds)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumaview::config::Theme;

    #[test]
    fn writer_reports_failure_preserves_the_file_and_retries_pending_changes() -> anyhow::Result<()>
    {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("settings.toml");
        let invalid = "theme = [";
        std::fs::write(&path, invalid)?;
        let worker_path = path.clone();
        let (send, receiver) = mpsc::channel();
        let (updates, reports) = async_channel::unbounded();
        let worker = thread::spawn(move || write_settings(&worker_path, receiver, updates));
        let before = Arc::new(Settings::default());
        let first = Arc::new(Settings {
            theme: Theme::Dark,
            ..Settings::default()
        });
        send.send((before, first.clone(), SystemTime::now()))?;
        assert!(matches!(reports.recv_blocking()?, WriteReport::Failed));
        assert_eq!(std::fs::read_to_string(&path)?, invalid);
        std::fs::write(&path, "future=76\n")?;
        let next = Arc::new(Settings {
            history: false,
            ..(*first).clone()
        });
        send.send((first, next.clone(), SystemTime::now()))?;
        drop(send);
        assert!(matches!(reports.recv_blocking()?, WriteReport::Saved(_)));
        worker.join().expect("writer finished");
        assert_eq!(Settings::load(&path)?, *next);
        assert!(std::fs::read_to_string(path)?.contains("future = 76"));
        Ok(())
    }

    #[test]
    fn recent_order_only_redraws_an_open_menu() {
        let empty = Settings::default();
        let mut one = empty.clone();
        one.recent.push("one.jpg".into());
        let mut two = one.clone();
        two.recent.insert(0, "two.jpg".into());
        assert!(!Preferences::redraw_viewer(&empty, &one, false, false));
        assert!(Preferences::redraw_viewer(&empty, &one, true, false));
        assert!(Preferences::redraw_settings(&empty, &one));
        assert!(Preferences::redraw_viewer(&one, &two, false, true));
        assert!(!Preferences::redraw_viewer(&one, &two, true, false));
        assert!(!Preferences::redraw_settings(&one, &two));
        assert!(Preferences::redraw_viewer(&two, &empty, true, false));
    }

    #[test]
    fn visible_preferences_change_the_affected_windows() {
        let initial = Settings::default();
        let mut updated = initial.clone();
        updated.prefetch = false;
        assert!(Preferences::redraw_settings(&initial, &updated));
        assert!(!Preferences::redraw_viewer(
            &initial, &updated, false, false
        ));
        updated.theme = Theme::Light;
        assert!(Preferences::redraw_viewer(&initial, &updated, false, false));
        updated.theme = initial.theme;
        updated.shortcuts.insert("open".into(), "f8".into());
        assert!(Preferences::redraw_viewer(&initial, &updated, false, false));
    }
}
