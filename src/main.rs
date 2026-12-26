#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod platform;
mod viewer;

use gpui::{App, AppContext, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size};
use std::path::PathBuf;
use viewer::Viewer;

fn main() {
    let path = std::env::args_os().nth(1).map(PathBuf::from);
    let application = gpui_platform::application();
    let (send, openings) = async_channel::bounded(16);
    application.on_open_urls(move |urls| {
        for path in urls.into_iter().filter_map(|url| platform::local_url(&url)) {
            let _ = send.try_send(path);
        }
    });
    application.run(move |cx: &mut App| {
        let path = path.or_else(|| openings.try_recv().ok());
        cx.set_app_identity("io.github.wudi341.LumaView", "LumaView");
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let options = WindowOptions {
            titlebar: Some(TitlebarOptions {
                title: Some("LumaView".into()),
                ..Default::default()
            }),
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(980.), px(680.)),
                cx,
            ))),
            window_min_size: Some(size(px(380.), px(320.))),
            app_id: Some("io.github.wudi341.LumaView".into()),
            ..Default::default()
        };
        let opened = cx.open_window(options, move |window, cx| {
            cx.new(|cx| Viewer::new(path, window, cx))
        });
        cx.spawn(async move |cx| match opened.await {
            Ok(window) => {
                cx.update(|cx| cx.activate(true));
                while let Ok(path) = openings.recv().await {
                    if window
                        .update(cx, |view, window, cx| view.open(path, window, cx))
                        .is_err()
                    {
                        break;
                    }
                }
            }
            Err(error) => {
                eprintln!("LumaView could not create its window: {error:#}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    });
}
