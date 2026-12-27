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
    platform_ready: Duration,
    launch_callback: Duration,
    submitted: HashSet<WindowId>,
    remaining: usize,
    success: Arc<AtomicBool>,
}

impl Global for Check {}

/// AppKit's terminate: may exit successfully without returning to Rust
/// main. Fail an unfinished probe during GPUI shutdown instead. Only the
/// diagnostic modes with temporary preferences register this handler.
pub fn require_completion(cx: &App, success: &Arc<AtomicBool>) {
    let success = success.clone();
    cx.on_app_quit(move |_| {
        let completed = success.load(Ordering::Acquire);
        // GPUI drives these futures after the windows have been dropped.
        async move {
            if !completed {
                std::process::exit(1);
            }
        }
    })
    .detach();
}

pub fn failed(error: &str, cx: &mut App) {
    if cx.has_global::<Check>() || cx.has_global::<Gallery>() {
        eprintln!("Image failed to load: {error}");
        cx.quit();
    }
}

impl Check {
    pub fn install(
        started: Instant,
        platform_ready: Duration,
        count: usize,
        success: Arc<AtomicBool>,
        cx: &mut App,
    ) {
        cx.set_global(Self {
            started,
            platform_ready,
            launch_callback: started.elapsed(),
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

    pub fn submitted(
        dimensions: (u32, u32),
        image: &gpui::RenderImage,
        window: &Window,
        cx: &mut App,
    ) {
        if !cx.has_global::<Self>()
            || !cx
                .global_mut::<Self>()
                .submitted
                .insert(window.window_handle().window_id())
        {
            return;
        }
        let submitted = cx.global::<Self>().started.elapsed();
        let raster = image.size(0);
        let (tw, th): (u32, u32) = (raster.width.into(), raster.height.into());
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
            let scale = window.scale_factor();
            let size = window.viewport_size();
            let vw = (f32::from(size.width) * scale).round() as u32;
            let vh = (f32::from(size.height) * scale).round() as u32;
            println!("LumaView initial raster | {tw}x{th} | {vw}x{vh} | {scale}");
            // Report after the timed callback. Off-thread file work can overlap
            // platform startup. These are wall-clock boundaries, not CPU costs.
            println!(
                "LumaView startup | {:.1} | {:.1} | {:.1} ms",
                check.platform_ready.as_secs_f64() * 1000.,
                check.launch_callback.as_secs_f64() * 1000.,
                submitted.as_secs_f64() * 1000.
            );
            check.remaining = check.remaining.saturating_sub(1);
            if check.remaining == 0 {
                check.success.store(true, Ordering::Release);
                cx.quit();
            }
        });
    }
}
