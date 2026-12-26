//! Explicit, local rendering check for machines with no interactive tester.
//! A successful paint and a subsequent OS frame callback are required.
//! This does not claim that the monitor displayed a particular color.
use gpui::{App, Global, Window};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

pub struct Check {
    started: Instant,
    submitted: bool,
    success: Arc<AtomicBool>,
}

impl Global for Check {}

impl Check {
    pub fn install(started: Instant, success: Arc<AtomicBool>, cx: &mut App) {
        cx.set_global(Self {
            started,
            submitted: false,
            success,
        });
        let limit = cx.background_executor().timer(Duration::from_secs(40));
        cx.spawn(async move |cx| {
            limit.await;
            cx.update(|cx| {
                eprintln!("No image frame was received within 40 seconds");
                cx.quit();
            });
        })
        .detach();
    }

    pub fn submitted(dimensions: (u32, u32), window: &Window, cx: &mut App) {
        if !cx.has_global::<Self>() || cx.global::<Self>().submitted {
            return;
        }
        cx.global_mut::<Self>().submitted = true;
        window.on_next_frame(move |window, cx| {
            let check = cx.global::<Self>();
            let device = window
                .gpu_specs()
                .map_or_else(|| "unspecified".to_string(), |gpu| gpu.device_name);
            let (width, height) = dimensions;
            println!(
                "LumaView frame ready | {width}x{height} | {:.1} ms | {device}",
                check.started.elapsed().as_secs_f64() * 1000.
            );
            check.success.store(true, Ordering::Release);
            cx.quit();
        });
    }
}
