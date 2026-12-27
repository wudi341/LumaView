//! Opt-in local measurement of navigation through a static directory.
//! Uses the normal GPUI key dispatch, viewer commands and native renderer.
use gpui::{AnyWindowHandle, App, AsyncApp, Global, Keystroke, Window};
use std::{
    io::Write,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

struct Frame {
    window: AnyWindowHandle,
    index: usize,
    count: usize,
    dimensions: (u32, u32),
    at: Instant,
}

pub struct Gallery {
    submitted: Option<usize>,
    frames: async_channel::Sender<Frame>,
}

impl Global for Gallery {}

impl Gallery {
    pub fn install(dwell: Duration, success: Arc<AtomicBool>, cx: &mut App) {
        let (frames, receive) = async_channel::bounded(2);
        cx.set_global(Self {
            submitted: None,
            frames,
        });
        let deadline = cx.background_executor().timer(Duration::from_secs(300));
        cx.spawn(async move |cx| {
            deadline.await;
            eprintln!("Gallery did not finish within five minutes");
            cx.update(|cx| cx.quit());
        })
        .detach();
        cx.spawn(async move |cx| {
            match measure(receive, dwell, cx).await {
                Ok(()) => success.store(true, Ordering::Release),
                Err(error) => eprintln!("Gallery measurement stopped: {error:#}"),
            }
            cx.update(|cx| cx.quit());
        })
        .detach();
    }

    pub fn submitted(
        index: usize,
        count: usize,
        dimensions: (u32, u32),
        window: &Window,
        cx: &mut App,
    ) {
        if !cx.has_global::<Self>() || cx.global::<Self>().submitted == Some(index) {
            return;
        }
        let gallery = cx.global_mut::<Self>();
        let first = gallery.submitted.is_none();
        gallery.submitted = Some(index);
        let frames = gallery.frames.clone();
        window.on_next_frame(move |window, _| {
            let at = Instant::now();
            if first {
                let cores = std::thread::available_parallelism().map_or(1, usize::from);
                let size = window.viewport_size();
                let scale = window.scale_factor();
                let width = (f32::from(size.width) * scale).round() as u32;
                let height = (f32::from(size.height) * scale).round() as u32;
                let device = window
                    .gpu_specs()
                    .map_or_else(|| "unspecified".to_string(), |gpu| gpu.device_name);
                println!("LumaView device | {cores} | {width}x{height} | {scale} | {device}");
            }
            let _ = frames.try_send(Frame {
                window: window.window_handle(),
                index,
                count,
                dimensions,
                at,
            });
        });
    }
}

async fn measure(
    receive: async_channel::Receiver<Frame>,
    dwell: Duration,
    cx: &mut AsyncApp,
) -> anyhow::Result<()> {
    let first = receive.recv().await?;
    let count = first.count;
    anyhow::ensure!(
        first.index == 0 && (2..=1024).contains(&count),
        "Use a directory of 2 to 1024 supported still images"
    );
    let next = Keystroke::parse("right").map_err(|_| anyhow::anyhow!("Invalid navigation key"))?;
    println!("LumaView gallery | {count} | {} ms", dwell.as_millis());
    for step in 1..=count {
        let wait = if step == 1 {
            Duration::from_millis(800)
        } else {
            dwell
        };
        cx.background_executor().timer(wait).await;
        let start = first.window.update(cx, |_, window, cx| {
            let start = Instant::now();
            window.dispatch_keystroke(next.clone(), cx);
            start
        })?;
        let frame = receive.recv().await?;
        anyhow::ensure!(
            frame.window == first.window
                && frame.index == step % count
                && frame.count == count
                && frame.at >= start,
            "Unexpected navigation during measurement"
        );
        let (w, h) = frame.dimensions;
        let ms = (frame.at - start).as_secs_f64() * 1000.;
        println!("LumaView step {step} | {w}x{h} | {ms:.3} ms");
        if step.is_multiple_of(100) {
            std::io::stdout().flush()?;
        }
    }
    cx.background_executor().timer(Duration::from_secs(2)).await;
    println!("LumaView idle start");
    std::io::stdout().flush()?;
    cx.background_executor().timer(Duration::from_secs(6)).await;
    println!("LumaView idle end");
    Ok(())
}
