//! Preferences are shared across GPUI windows. One writer coalesces bursts
//! of navigation and resize events and flushes the last state at shutdown.
use gpui::{App, Bounds, Global, Window, WindowBounds, point, px, size};
use lumaview::config::{Edits, Geometry, Settings};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

type Snapshot = Arc<Settings>;
type Change = (Snapshot, Snapshot);

pub struct Preferences {
    settings: Snapshot,
    writer: Option<mpsc::Sender<Change>>,
    worker: Option<thread::JoinHandle<()>>,
    failed: Arc<AtomicBool>,
}

impl Global for Preferences {}

fn write_settings(
    path: &std::path::Path,
    edits: mpsc::Receiver<Change>,
    updates: async_channel::Sender<Change>,
    failed: &AtomicBool,
) {
    let mut pending = None;
    while let Ok((before, mut after)) = edits.recv() {
        let changes = pending.get_or_insert_with(|| Edits::new(before));
        let start = Instant::now();
        loop {
            changes.record(after.clone());
            if start.elapsed() >= Duration::from_secs(2) {
                break;
            }
            let Ok((_, next)) = edits.recv_timeout(Duration::from_millis(220)) else {
                break;
            };
            after = next;
        }
        match changes.save(path) {
            Ok(merged) => {
                failed.store(false, Ordering::Release);
                pending = None;
                if merged != *after {
                    let _ = updates.try_send((after, Arc::new(merged)));
                }
            }
            Err(_) => failed.store(true, Ordering::Release),
        }
    }
}

impl Preferences {
    pub fn temporary(cx: &mut App) {
        cx.set_global(Self {
            settings: Arc::new(Settings {
                history: false,
                restore_window: false,
                prefetch: false,
                ..Default::default()
            }),
            writer: None,
            worker: None,
            failed: Arc::new(AtomicBool::new(false)),
        });
    }

    pub fn install(cx: &mut App) {
        let path = Settings::file();
        let loaded = path.as_ref().and_then(|p| Settings::load(p).ok());
        let failed = Arc::new(AtomicBool::new(loaded.is_none()));
        let (tx, rx) = mpsc::channel();
        let (updates, merged) = async_channel::unbounded();
        let flag = failed.clone();
        let worker = path.filter(|_| loaded.is_some()).and_then(|path| {
            thread::Builder::new()
                .name("lumaview-settings".into())
                .spawn(move || write_settings(&path, rx, updates, &flag))
                .ok()
        });
        if worker.is_none() {
            failed.store(true, Ordering::Release);
        }
        let settings = loaded.unwrap_or_default();
        crate::viewer::cache_budget(settings.cache_mib);
        cx.set_global(Self {
            settings: Arc::new(settings),
            writer: worker.as_ref().map(|_| tx),
            worker,
            failed,
        });
        cx.spawn(async move |cx| {
            while let Ok((original, saved)) = merged.recv().await {
                cx.update(|cx| {
                    // Do not roll back edits made while the disk write was in flight.
                    if Arc::ptr_eq(&cx.global::<Self>().settings, &original) {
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
        cx.global::<Self>().failed.load(Ordering::Acquire)
    }

    pub fn get(cx: &App) -> &Settings {
        &cx.global::<Self>().settings
    }

    pub fn edit(cx: &mut App, edit: impl FnOnce(&mut Settings)) {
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
        if let Some(tx) = &this.writer
            && tx.send((this.settings.clone(), next.clone())).is_err()
        {
            this.failed.store(true, Ordering::Release);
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
