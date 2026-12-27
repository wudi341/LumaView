#![cfg_attr(
    not(all(target_os = "macos", feature = "native-session")),
    forbid(unsafe_code)
)]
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
const MAX_OPEN: usize = 16;

fn viewer_count(cx: &App) -> usize {
    cx.windows()
        .iter()
        .filter(|w| w.downcast::<Viewer>().is_some())
        .count()
}

fn open_window(path: Option<PathBuf>, cx: &mut App) {
    open_window_at(path, viewer_count(cx), cx);
}

fn open_windows(paths: impl Iterator<Item = PathBuf>, cx: &mut App) {
    // GPUI schedules window creation. During one event, the previous
    // windows may not yet appear in cx.windows().
    let first = viewer_count(cx);
    for (offset, path) in paths.take(MAX_OPEN).enumerate() {
        open_window_at(Some(path), first + offset, cx);
    }
}

fn open_window_at(path: Option<PathBuf>, index: usize, cx: &mut App) {
    let awaiting_files = path.is_none() && cx.has_global::<diagnostics::Check>();
    let bounds = Preferences::bounds(cx, index);
    #[cfg(target_os = "linux")]
    let restore =
        index > 0 || Preferences::get(cx).restore_window && Preferences::get(cx).window.is_some();
    // Window creation initializes the graphics backend. Give the file
    // worker that time to produce a preview without waiting on the UI.
    let opening = path.map(|path| {
        let size = bounds.get_bounds().size;
        // Refine against GPUI's actual scale after mapping the window.
        let prefs = Preferences::get(cx);
        let saved = prefs.window.filter(|_| index == 0 && prefs.restore_window);
        let hint = platform::opening_scale(bounds.get_bounds(), saved.map(|s| s.scale_milli));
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
        Ok(_) => cx.update(|cx| {
            cx.activate(true);
            if awaiting_files {
                use std::io::Write;
                println!("LumaView waiting for files");
                let _ = std::io::stdout().flush();
            }
        }),
        Err(error) => {
            eprintln!("LumaView could not create its window: {error:#}");
            cx.update(|cx| {
                if viewer_count(cx) == 0 {
                    cx.quit();
                }
            });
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
    let mut check = 0;
    let mut gallery = None;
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
        if arg == "--build-info" {
            println!("LumaView {}", env!("CARGO_PKG_VERSION"));
            println!("os={}", std::env::consts::OS);
            println!("arch={}", std::env::consts::ARCH);
            println!("heic={}", cfg!(feature = "heic"));
            println!("native-session={}", cfg!(feature = "native-session"));
            println!("runtime-shaders={}", cfg!(feature = "runtime-shaders"));
            return ExitCode::SUCCESS;
        }
        if arg == "--help" || arg == "-h" {
            println!(
                "LumaView {}\nUsage: lumaview [--] [IMAGE | DIRECTORY]...\nOpen up to 16 local paths in separate windows.\nUse --build-info to list the platform and enabled features.\nUse --check-window IMAGE to verify a native render and exit.\nUse --check-gallery DELAY_MS DIRECTORY to time a loop through 2 to 1024 still images (5 minute limit).",
                env!("CARGO_PKG_VERSION")
            );
            return ExitCode::SUCCESS;
        }
        if cfg!(target_os = "macos") && (arg == "--check-open-event" || arg == "--check-open-batch")
        {
            // No positional file is allowed. Only an OS-delivered URL can
            // paint an image in this diagnostic session.
            check = if arg == "--check-open-event" { 1 } else { 3 };
            args.next();
            if args.len() != 0 {
                return ExitCode::FAILURE;
            }
        } else if arg == "--check-gallery" {
            args.next();
            let delay = args.next().and_then(|v| v.to_str()?.parse::<u64>().ok());
            let Some(ms @ 0..=1000) = delay.filter(|_| {
                args.len() == 1
                    && args
                        .peek()
                        .is_some_and(|folder| std::path::Path::new(folder).is_dir())
            }) else {
                eprintln!("Expected a delay between 0 and 1000 ms and a directory");
                return ExitCode::FAILURE;
            };
            gallery = Some(std::time::Duration::from_millis(ms));
        } else if arg == "--check-window" || arg == "--check-windows" {
            let single = arg == "--check-window";
            args.next();
            check = args.len();
            if (single && check != 1) || (!single && !(2..=MAX_OPEN).contains(&check)) {
                eprintln!("Unexpected number of local image paths");
                return ExitCode::FAILURE;
            }
        } else if arg == "--" {
            args.next();
        }
    }
    let mut arguments: Vec<_> = args.take(MAX_OPEN).map(PathBuf::from).collect();
    let application = gpui_platform::application();
    let platform_ready = started.elapsed();
    let (send, openings) = async_channel::bounded(16);
    application.on_open_urls(move |urls| {
        let paths: Vec<_> = urls
            .into_iter()
            .filter_map(|url| platform::local_url(&url))
            .take(MAX_OPEN)
            .collect();
        if !paths.is_empty() {
            let _ = send.try_send(paths);
        }
    });
    application.run(move |cx: &mut App| {
        cx.set_app_identity(IDENTIFIER, "LumaView");
        if check > 0 || gallery.is_some() {
            diagnostics::require_completion(cx, &success);
        }
        if let Some(dwell) = gallery {
            Preferences::temporary(cx);
            Preferences::edit(cx, |settings| settings.prefetch = true);
            diagnostics::Gallery::install(dwell, success, cx);
        } else if check > 0 {
            diagnostics::Check::install(started, platform_ready, check, success, cx);
            Preferences::temporary(cx);
        } else {
            Preferences::install(cx);
        }
        native_menu::install(cx);
        cx.on_window_closed(|cx, _| {
            if viewer_count(cx) == 0 {
                cx.quit();
            }
        })
        .detach();
        if arguments.is_empty() {
            arguments = openings.try_recv().unwrap_or_default();
        }
        if arguments.is_empty() {
            open_window(None, cx);
        } else {
            open_windows(arguments.into_iter(), cx);
        }
        cx.spawn(async move |cx| {
            while let Ok(paths) = openings.recv().await {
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
                                viewer.open_group(paths, window, cx);
                            });
                        }
                        None => open_windows(paths.into_iter(), cx),
                    }
                });
            }
        })
        .detach();
    });
    if (check > 0 || gallery.is_some()) && !ready.load(Ordering::Acquire) {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
