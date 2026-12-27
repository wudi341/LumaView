#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod diagnostics;
mod keys;
mod native_menu;
mod platform;
mod preferences;
mod settings;
mod ui;
mod viewer;

use gpui::{App, AppContext, TitlebarOptions, WindowOptions, px, size};
use preferences::Preferences;
use std::path::PathBuf;
use viewer::{Opening, Viewer};

const IDENTIFIER: &str = "io.github.wudi341.LumaView";

fn open_window(path: Option<PathBuf>, cx: &mut App) {
    let secondary = cx
        .windows()
        .iter()
        .any(|w| w.downcast::<Viewer>().is_some());
    let bounds = Preferences::bounds(cx, secondary);
    #[cfg(target_os = "linux")]
    let restore =
        !secondary && Preferences::get(cx).restore_window && Preferences::get(cx).window.is_some();
    // Window creation initializes the graphics backend. Give the file
    // worker that time to produce a preview without waiting on the UI.
    let opening = path.map(|path| {
        let size = bounds.get_bounds().size;
        // The display scale becomes available when GPUI creates the window.
        // Follow up with a sharper view if needed once it is known.
        let hint = if cfg!(target_os = "macos") { 2. } else { 1. };
        let pixels = [size.width, size.height].map(|v| (f32::from(v) * hint).ceil() as u32);
        Opening::start(path, pixels, cx)
    });
    let options = WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some("LumaView".into()),
            ..Default::default()
        }),
        window_bounds: Some(bounds),
        window_min_size: Some(size(px(380.), px(320.))),
        app_id: Some(IDENTIFIER.into()),
        #[cfg(target_os = "linux")]
        icon: platform::icon(),
        ..Default::default()
    };
    let opened = cx.open_window(options, move |window, cx| {
        #[cfg(target_os = "linux")]
        if restore {
            platform::restore_position(window, bounds);
        }
        cx.new(|cx| Viewer::new(opening, window, cx))
    });
    cx.spawn(async move |cx| match opened.await {
        Ok(_) => cx.update(|cx| cx.activate(true)),
        Err(error) => {
            eprintln!("LumaView could not create its window: {error:#}");
            if !secondary {
                cx.update(|cx| cx.quit());
            }
        }
    })
    .detach();
}

fn main() -> std::process::ExitCode {
    use std::{
        process::ExitCode,
        sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
        },
    };
    let started = std::time::Instant::now();
    let mut check = false;
    let ready = Arc::new(AtomicBool::new(false));
    let success = ready.clone();
    let mut args = std::env::args_os().skip(1).peekable();
    if let Some(arg) = args.peek() {
        #[cfg(feature = "native-session")]
        if arg == "--native-session" {
            args.next();
            if args.len() == 1
                && let Some(folder) = args.next()
            {
                return viewer::acceptance::run(folder.into());
            }
            return ExitCode::FAILURE;
        }
        if arg == "--version" || arg == "-V" {
            println!("LumaView {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        if arg == "--help" || arg == "-h" {
            println!(
                "LumaView {}\nUsage: lumaview [--] [IMAGE | DIRECTORY]...\nOpen up to 16 local paths in separate windows.\nUse --check-window IMAGE to verify a native render and exit.",
                env!("CARGO_PKG_VERSION")
            );
            return ExitCode::SUCCESS;
        }
        if cfg!(target_os = "macos") && arg == "--check-open-event" {
            // No positional file is allowed. Only an OS-delivered URL can
            // paint an image in this diagnostic session.
            check = true;
            args.next();
            if args.len() != 0 {
                return ExitCode::FAILURE;
            }
        } else if arg == "--check-window" {
            check = true;
            args.next();
            if args.len() != 1 {
                eprintln!("Expected a single local image path");
                return ExitCode::FAILURE;
            }
        } else if arg == "--" {
            args.next();
        }
    }
    let mut arguments = args.map(PathBuf::from);
    let application = gpui_platform::application();
    let (send, openings) = async_channel::bounded(16);
    application.on_open_urls(move |urls| {
        for path in urls.into_iter().filter_map(|url| platform::local_url(&url)) {
            let _ = send.try_send(path);
        }
    });
    application.run(move |cx: &mut App| {
        cx.set_app_identity(IDENTIFIER, "LumaView");
        if check {
            diagnostics::Check::install(started, success, cx);
            Preferences::temporary(cx);
        } else {
            Preferences::install(cx);
        }
        native_menu::install(cx);
        cx.on_window_closed(|cx, _| {
            if !cx
                .windows()
                .iter()
                .any(|w| w.downcast::<Viewer>().is_some())
            {
                cx.quit();
            }
        })
        .detach();
        let path = arguments.next().or_else(|| openings.try_recv().ok());
        open_window(path, cx);
        for path in arguments.take(15) {
            open_window(Some(path), cx);
        }
        cx.spawn(async move |cx| {
            while let Ok(path) = openings.recv().await {
                cx.update(|cx| {
                    let viewer = cx
                        .active_window()
                        .and_then(|w| w.downcast::<Viewer>())
                        .or_else(|| {
                            cx.windows()
                                .into_iter()
                                .find_map(|w| w.downcast::<Viewer>())
                        });
                    match viewer {
                        Some(handle) => {
                            let _ = handle.update(cx, |viewer, window, cx| {
                                window.activate_window();
                                viewer.open(path, window, cx);
                            });
                        }
                        None => open_window(Some(path), cx),
                    }
                });
            }
        })
        .detach();
    });
    if check && !ready.load(Ordering::Acquire) {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
