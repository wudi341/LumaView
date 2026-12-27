//! Explicit, local rendering check for machines with no interactive tester.
//! A successful paint and a subsequent OS frame callback are required.
//! This does not claim that the monitor displayed a particular color.
mod gallery;
pub use gallery::Gallery;

use gpui::{App, Global, Window, WindowId};
use std::{
    collections::HashSet,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

pub struct Check {
    started: Instant,
    submitted: HashSet<WindowId>,
    remaining: usize,
    success: Arc<AtomicBool>,
}

impl Global for Check {}

pub fn failed(cx: &mut App) {
    if cx.has_global::<Check>() || cx.has_global::<Gallery>() {
        eprintln!("Could not render the requested image");
        cx.defer(|cx| cx.quit());
    }
}

impl Check {
    pub fn install(started: Instant, count: usize, success: Arc<AtomicBool>, cx: &mut App) {
        cx.set_global(Self {
            started,
            submitted: HashSet::new(),
            remaining: count,
            success,
        });
        let limit = cx.background_executor().timer(Duration::from_secs(40));
        cx.spawn(async move |cx| {
            limit.await;
            cx.update(|cx| {
                eprintln!(
                    "Missing image frames after 40 seconds: {}",
                    cx.global::<Self>().remaining
                );
                cx.quit();
            });
        })
        .detach();
    }

    pub fn submitted(dimensions: (u32, u32), window: &Window, cx: &mut App) {
        if !cx.has_global::<Self>()
            || !cx
                .global_mut::<Self>()
                .submitted
                .insert(window.window_handle().window_id())
        {
            return;
        }
        window.on_next_frame(move |window, cx| {
            let check = cx.global_mut::<Self>();
            let device = window
                .gpu_specs()
                .map_or_else(|| "unspecified".to_string(), |gpu| gpu.device_name);
            let (width, height) = dimensions;
            println!(
                "LumaView frame ready | {width}x{height} | {:.1} ms | {device}",
                check.started.elapsed().as_secs_f64() * 1000.
            );
            check.remaining = check.remaining.saturating_sub(1);
            if check.remaining == 0 {
                check.success.store(true, Ordering::Release);
                cx.quit();
            }
        });
    }
}
