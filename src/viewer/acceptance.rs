//! Native integration checks. Compiled only for the separate test binary.
//! Drive the real view via GPUI input events on a disposable desktop.
mod detail;
mod endurance;
use super::Viewer;
use crate::preferences::Preferences;
use anyhow::{Context as _, Result, bail, ensure};
pub(super) use endurance::observe_photo;
pub(crate) use endurance::{report_memory, verify_number};
use gpui::{
    AnyWindowHandle, App, AsyncApp, ExternalPaths, FileDropEvent, FutureExt as _, Keystroke,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PinchEvent, PlatformInput,
    ScrollDelta, ScrollEvent, WindowHandle, point, px,
};
use lumaview::{geometry::Zoom, transform::Transform};
use std::{
    path::PathBuf,
    process::ExitCode,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

// Debug builds on small hosted machines may need several seconds for
// each 45 MP JPEG, even with only a small crop retained.
const TIMEOUT: Duration = Duration::from_secs(30);

pub(crate) fn run(folder: PathBuf) -> ExitCode {
    let passed = Arc::new(AtomicBool::new(false));
    let success = passed.clone();
    gpui_platform::application().run(move |cx| {
        cx.set_app_identity(crate::IDENTIFIER, "LumaView");
        crate::diagnostics::require_completion(cx, &success);
        Preferences::temporary(cx);
        Preferences::edit(cx, |prefs| prefs.prefetch = true);
        crate::native_menu::install(cx);
        crate::open_window(Some(folder), cx);
        cx.spawn(async move |cx| {
            match exercise(cx).await {
                Ok(()) => {
                    println!("Native session passed");
                    success.store(true, Ordering::Release);
                }
                Err(error) => eprintln!("Native session failed: {error:#}"),
            }
            cx.update(|cx| cx.quit());
        })
        .detach();
    });
    if passed.load(Ordering::Acquire) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

async fn wait<T>(cx: &AsyncApp, label: &str, condition: impl Fn(&App) -> Option<T>) -> Result<T> {
    let start = Instant::now();
    loop {
        if let Some(result) = cx.update(|cx| condition(cx)) {
            return Ok(result);
        }
        ensure!(start.elapsed() < TIMEOUT, "Timed out waiting for {label}");
        cx.background_executor()
            .timer(Duration::from_millis(10))
            .await;
    }
}

fn press(window: AnyWindowHandle, cx: &mut AsyncApp, key: &'static str) -> Result<()> {
    let stroke = Keystroke::parse(key).map_err(|_| anyhow::anyhow!("Bad key {key}"))?;
    window.update(cx, |_, window, cx| {
        // GPUI activates a keyboard-focused button on release. Its
        // dispatch_keystroke helper only produces the down event.
        window.dispatch_keystroke(stroke.clone(), cx);
        window.dispatch_event(
            PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke: stroke }),
            cx,
        );
    })
}

async fn frame(window: AnyWindowHandle, cx: &mut AsyncApp, phase: &str) -> Result<()> {
    let (send, receive) = async_channel::bounded(1);
    window.update(cx, |_, window, _| {
        window.on_next_frame(move |_, _| {
            let _ = send.try_send(());
        });
    })?;
    // Do not synthesize a redraw. A missing platform callback should fail
    // here with its context instead of hanging until the process is killed.
    receive
        .recv()
        .with_timeout(TIMEOUT, cx.background_executor())
        .await
        .with_context(|| format!("Timed out waiting for a native frame during {phase}"))?
        .with_context(|| format!("Window closed before a frame during {phase}"))?;
    Ok(())
}

struct Session<'a> {
    cx: &'a mut AsyncApp,
    handle: WindowHandle<Viewer>,
}

impl Session<'_> {
    async fn check(&mut self, label: &str, predicate: impl Fn(&Viewer) -> bool) -> Result<()> {
        let handle = self.handle;
        wait(self.cx, label, |cx| {
            let viewer = handle.read(cx).ok()?;
            (viewer.jobs.load.is_none()
                && viewer.jobs.transform.is_none()
                && viewer.error.is_none()
                && predicate(viewer))
            .then_some(())
        })
        .await?;
        // Let the invalidated scene reach a platform frame boundary before readback.
        frame(handle.into(), self.cx, label).await?;
        frame(handle.into(), self.cx, label).await?;
        ensure!(
            handle.read_with(self.cx, |v, _| predicate(v))?,
            "Unstable state: {label}"
        );
        println!("Verified {label}");
        Ok(())
    }

    fn key(&mut self, key: &'static str) -> Result<()> {
        press(self.handle.into(), self.cx, key)
    }

    fn send(&mut self, event: PlatformInput) -> Result<()> {
        let window: AnyWindowHandle = self.handle.into();
        window.update(self.cx, |_, window, cx| {
            window.dispatch_event(event, cx);
        })
    }

    fn position(&mut self) -> Result<lumaview::geometry::Placement> {
        self.handle
            .update(self.cx, |v, w, _| {
                v.space(w).map(|space| v.view.place(space))
            })?
            .context("No image placement")
    }

    fn check_image(&mut self, rotated: bool) -> Result<()> {
        // X11 additionally uses independent server readback in verify_x11.py.
        if !cfg!(any(target_os = "macos", target_os = "windows")) {
            return Ok(());
        }
        let image = self
            .handle
            .update(self.cx, |_, window, _| window.render_to_image())??;
        let (w, h) = image.dimensions();
        ensure!(w >= 128 && h >= 128, "Unusable native frame size");
        let (dx, dy) = if rotated { (0, 16) } else { (16, 0) };
        let left = image.get_pixel(w / 2 - dx, h / 2 - dy).0;
        let right = image.get_pixel(w / 2 + dx, h / 2 + dy).0;
        if let Some(folder) = std::env::var_os("LUMAVIEW_FRAME_DIR") {
            let name = if rotated {
                "rotated.png"
            } else {
                "original.png"
            };
            let file = std::fs::File::create_new(PathBuf::from(folder).join(name))?;
            image.write_to(&mut std::io::BufWriter::new(file), image::ImageFormat::Png)?;
        }
        ensure!(
            red(left) && blue(right),
            "Native sample mismatch: {left:?} {right:?}"
        );
        println!("Verified native RGBA readback {w}x{h} rotated={rotated} {left:?} {right:?}");
        Ok(())
    }
}

fn red([r, g, b, a]: [u8; 4]) -> bool {
    r > 130 && g < 105 && b < 100 && a > 240
}
fn blue([r, g, b, a]: [u8; 4]) -> bool {
    b > 110 && r < 90 && g > 65 && a > 240
}

async fn exercise(cx: &mut AsyncApp) -> Result<()> {
    let handle = wait(cx, "main window", |cx| {
        cx.windows()
            .into_iter()
            .find_map(|w| w.downcast::<Viewer>())
    })
    .await?;
    let mut s = Session { cx, handle };
    let at = |v: &Viewer, i| {
        v.catalog.len() == 3
            && v.catalog.index() == i
            && v.catalog.current() == v.path.as_deref()
            && v.display.is_some()
    };
    s.check("natural directory selection", |v| at(v, 0)).await?;
    s.check_image(false)?;
    s.key("up")?;
    s.check("clockwise rotation", |v| {
        v.display
            .as_ref()
            .is_some_and(|d| d.dimensions() == (48, 64))
    })
    .await?;
    s.check_image(true)?;
    s.clipboard().await?;
    s.key("down")?;
    s.check("counterclockwise rotation", |v| {
        v.display
            .as_ref()
            .is_some_and(|d| d.applied == Transform::default())
    })
    .await?;
    s.key("f")?;
    s.check("horizontal flip", |v| {
        v.display
            .as_ref()
            .is_some_and(|d| d.applied == Transform::default().horizontal())
    })
    .await?;
    s.key(if cfg!(target_os = "macos") {
        "cmd-f"
    } else {
        "ctrl-f"
    })?;
    s.check("vertical flip exactly once", |v| {
        v.display
            .as_ref()
            .is_some_and(|d| d.applied == Transform::default().horizontal().vertical())
    })
    .await?;
    s.key("right")?;
    s.check("second image", |v| at(v, 1)).await?;
    s.gestures().await?;
    s.key("end")?;
    s.check("animated GIF", |v| {
        at(v, 2)
            && v.display
                .as_ref()
                .is_some_and(|d| d.pixels.frame_count() == 3)
    })
    .await?;
    s.key("p")?;
    s.check("animated GIF pause", |v| v.jobs.animation.is_none())
        .await?;
    let paused = handle
        .read_with(s.cx, |v, _| v.display.as_ref().map(|d| d.frame))?
        .context("No animation frame")?;
    s.key("n")?;
    s.check("next frame", |v| {
        v.display
            .as_ref()
            .is_some_and(|d| d.frame == (paused + 1) % 3)
    })
    .await?;
    s.key("b")?;
    s.check("previous frame", |v| {
        v.display.as_ref().is_some_and(|d| d.frame == paused)
    })
    .await?;
    s.key("right")?;
    s.check("wrap to first", |v| at(v, 0)).await?;
    s.key("t")?;
    s.check("decoded filmstrip", |v| {
        v.strip && v.thumbnails.values().filter(|t| t.is_some()).count() == 3
    })
    .await?;
    s.key("c")?;
    s.check("pinned comparison", |v| at(v, 1) && v.reference.is_some())
        .await?;
    s.key("escape")?;
    s.check("exit comparison", |v| at(v, 1) && v.reference.is_none())
        .await?;
    s.key("i")?;
    s.check("image information", |v| v.info && v.metadata.is_some())
        .await?;
    s.key("escape")?;
    s.key("t")?;
    s.key("shift-f10")?;
    s.check("context menu", |v| v.popup.is_some()).await?;
    s.key("escape")?;
    s.check("dismiss context menu", |v| v.popup.is_none())
        .await?;
    s.windows().await?;
    s.drop_files().await?;
    s.playback_and_fullscreen().await?;
    #[cfg(target_os = "macos")]
    s.open_panels().await?;
    if std::env::var_os("LUMAVIEW_TEST_PICKER").is_some() {
        s.dialogs().await?;
    }
    if let Some(photo) = std::env::var_os("LUMAVIEW_TEST_DETAIL") {
        s.large_detail(photo.into()).await?;
    }
    if let Some(folder) = std::env::var_os("LUMAVIEW_TEST_BURST") {
        s.resume_after_pause(folder.into()).await?;
    }
    if let Some(folder) = std::env::var_os("LUMAVIEW_TEST_4K") {
        s.compact_fit(folder.into()).await?;
    }
    if let Some(photo) = std::env::var_os("LUMAVIEW_TEST_PNG_FIT") {
        s.stable_png_fit(photo.into()).await?;
    }
    Ok(())
}

impl Session<'_> {
    #[cfg(target_os = "macos")]
    async fn open_panels(&mut self) -> Result<()> {
        use objc2_app_kit::{NSApplication, NSOpenPanel};

        for (key, directory) in [("cmd-o", false), ("cmd-shift-o", true)] {
            self.key(key)?;
            let panel = wait(self.cx, "AppKit open panel", |_| {
                let app = NSApplication::sharedApplication(objc2::MainThreadMarker::new()?);
                app.windows().into_iter().find_map(|window| {
                    window
                        .downcast::<NSOpenPanel>()
                        .ok()
                        .filter(|p| p.isVisible())
                })
            })
            .await?;
            ensure!(
                panel.canChooseDirectories() == directory
                    && panel.canChooseFiles() != directory
                    && panel.allowsMultipleSelection() != directory,
                "Incorrect NSOpenPanel selection mode"
            );
            // Allow AppKit's remote view to complete its presentation.
            self.cx
                .background_executor()
                .timer(Duration::from_millis(600))
                .await;
            ensure!(panel.isVisible(), "AppKit panel closed before cancellation");
            // SAFETY: this is our own retained NSOpenPanel, on the main
            // thread. AppKit allows a nil sender for programmatic cancel:.
            // This call is compiled only in the separate macOS test driver.
            #[expect(unsafe_code, reason = "objc2 marks the untyped action sender unsafe")]
            unsafe {
                panel.cancel(None)
            };
            self.check("cancelled AppKit open panel", |v| {
                v.jobs.picker.is_none()
                    && v.catalog.index() == 0
                    && v.path.as_ref().is_some_and(|p| p.ends_with("图 1 #.png"))
            })
            .await?;
        }
        println!("Verified NSOpenPanel file and folder modes and cancellation");
        Ok(())
    }

    async fn playback_and_fullscreen(&mut self) -> Result<()> {
        self.handle.update(self.cx, |_, window, cx| {
            window.activate_window();
            Preferences::edit(cx, |p| p.slideshow_secs = 1);
        })?;
        self.key("s")?;
        self.check("timed slideshow start", |v| {
            v.slideshow && v.jobs.slide.is_some()
        })
        .await?;
        self.check("automatic slideshow advance", |v| {
            v.catalog.index() == 1 && v.slideshow
        })
        .await?;
        self.key("escape")?;
        self.check("slideshow stop", |v| !v.slideshow && v.jobs.slide.is_none())
            .await?;
        self.key("home")?;
        self.check("first image after slideshow", |v| v.catalog.index() == 0)
            .await?;
        for (key, fullscreen) in [("f11", true), ("escape", false)] {
            self.key(key)?;
            let start = Instant::now();
            loop {
                if self
                    .handle
                    .update(self.cx, |_, window, _| window.is_fullscreen())?
                    == fullscreen
                {
                    break;
                }
                ensure!(
                    start.elapsed() < TIMEOUT,
                    "Fullscreen transition failed for {key}"
                );
                self.cx
                    .background_executor()
                    .timer(Duration::from_millis(40))
                    .await;
            }
            // AppKit changes the style mask before completing the Space animation.
            if cfg!(target_os = "macos") {
                self.cx
                    .background_executor()
                    .timer(Duration::from_millis(900))
                    .await;
            }
            frame(self.handle.into(), self.cx, key).await?;
            ensure!(
                self.handle
                    .update(self.cx, |_, window, _| window.is_fullscreen())?
                    == fullscreen,
                "Unstable fullscreen state"
            );
        }
        println!("Verified fullscreen entry and exit with F11 and Escape");
        Ok(())
    }

    async fn dialogs(&mut self) -> Result<()> {
        use std::io::Write;
        for (key, mode) in [("ctrl-o", "select"), ("ctrl-shift-o", "cancel")] {
            println!("LumaView picker {mode}");
            std::io::stdout().flush()?;
            self.key(key)?;
            ensure!(
                self.handle
                    .read_with(self.cx, |v, _| v.jobs.picker.is_some())?,
                "File picker did not start"
            );
            self.check("native picker result", |v| {
                v.jobs.picker.is_none()
                    && v.scanning.is_none()
                    && v.catalog.index() == 1
                    && v.display.is_some()
                    && v.path.as_ref().is_some_and(|p| p.ends_with("图 2 #.avif"))
            })
            .await?;
        }
        println!("Verified native file selection and folder dialog cancellation");
        Ok(())
    }

    async fn drop_files(&mut self) -> Result<()> {
        let folder = self
            .handle
            .read_with(self.cx, |v, _| v.path.as_ref()?.parent().map(PathBuf::from))?
            .context("No image directory")?;
        let paths = ["图 1 #.png", "图 10 #.gif", "图 2 #.avif"].map(|name| folder.join(name));
        let position = point(px(110.), px(112.));
        let start = FileDropEvent::Entered {
            position,
            paths: ExternalPaths(paths.iter().cloned().collect()),
        };
        self.send(PlatformInput::FileDrop(start.clone()))?;
        self.send(PlatformInput::FileDrop(FileDropEvent::Exited))?;
        self.check("cancelled external drag", |v| {
            v.external_paths.is_empty() && v.path.as_ref() == Some(&paths[2])
        })
        .await?;
        // A keystroke can suppress hover immediately before a real drop.
        self.key("0")?;
        self.send(PlatformInput::FileDrop(start))?;
        self.send(PlatformInput::FileDrop(FileDropEvent::Pending { position }))?;
        self.send(PlatformInput::FileDrop(FileDropEvent::Submit { position }))?;
        self.send(PlatformInput::FileDrop(FileDropEvent::Ended))?;
        let primary: AnyWindowHandle = self.handle.into();
        let others = wait(self.cx, "three image windows after drop", |cx| {
            let windows = cx.windows();
            if windows.len() != paths.len() {
                return None;
            }
            let mut remaining = paths.iter().collect::<std::collections::HashSet<_>>();
            for window in &windows {
                let v = window.downcast::<Viewer>()?.read(cx).ok()?;
                if v.jobs.load.is_some()
                    || v.display.is_none()
                    || v.error.is_some()
                    || !remaining.remove(v.path.as_ref()?)
                    || (*window == primary && v.path.as_ref()? != &paths[0])
                {
                    return None;
                }
            }
            Some(
                windows
                    .into_iter()
                    .filter(|&w| w != primary)
                    .collect::<Vec<_>>(),
            )
        })
        .await?;
        for other in others {
            press(
                other,
                self.cx,
                if cfg!(target_os = "macos") {
                    "cmd-w"
                } else {
                    "ctrl-w"
                },
            )?;
        }
        wait(self.cx, "closing dropped windows", |cx| {
            (cx.windows().len() == 1).then_some(())
        })
        .await?;
        self.check("multi-file drop and independent window close", |v| {
            v.external_paths.is_empty() && v.path.as_ref() == Some(&paths[0])
        })
        .await
    }

    async fn clipboard(&mut self) -> Result<()> {
        let path = self
            .handle
            .read_with(self.cx, |v, _| v.path.clone())?
            .context("Expected path")?;
        self.key(if cfg!(target_os = "macos") {
            "cmd-shift-c"
        } else {
            "ctrl-shift-c"
        })?;
        wait(self.cx, "Unicode clipboard path", |cx| {
            let item = cx.read_from_clipboard()?.text()?;
            (item == path.to_str()?).then_some(())
        })
        .await?;
        self.key(if cfg!(target_os = "macos") {
            "cmd-c"
        } else {
            "ctrl-c"
        })?;
        self.check("image clipboard write", |v| {
            v.jobs.copy.is_none()
                && v.notice
                    .as_ref()
                    .is_some_and(|m| m == "Image copied" || m == "已复制图片")
        })
        .await?;
        // Request the image again through the OS, without holding the app's
        // clipboard owner lock or blocking the foreground event loop.
        self.cx
            .background_executor()
            .spawn(async {
                let mut clipboard = arboard::Clipboard::new()?;
                let image = clipboard.get_image()?;
                ensure!(
                    (image.width, image.height) == (48, 64),
                    "Incorrect clipboard rotation"
                );
                let sample = |y: usize| -> [u8; 4] {
                    let offset = (y * image.width + image.width / 2) * 4;
                    std::array::from_fn(|i| image.bytes[offset + i])
                };
                let (a, b) = (sample(16), sample(48));
                ensure!(red(a) && blue(b), "Clipboard samples {a:?} {b:?}");
                Ok::<_, anyhow::Error>(())
            })
            .await?;
        println!("Verified Unicode clipboard path and rotated image readback");
        Ok(())
    }

    async fn gestures(&mut self) -> Result<()> {
        self.key("0")?;
        self.check("fit", |v| v.view.zoom == Zoom::Fit).await?;
        let before = self.position()?;
        let anchor = [
            before.origin[0] + before.extent[0] * 0.33,
            before.origin[1] + before.extent[1] * 0.42,
        ];
        let position = point(px(anchor[0]), px(anchor[1]));
        self.send(PlatformInput::Scroll(ScrollEvent {
            position,
            delta: ScrollDelta::Lines(point(0., 1.)),
            ..Default::default()
        }))?;
        let after = self.position()?;
        ensure!(
            after.scale > before.scale
                && before.pixel_at(anchor, [64, 48]) == after.pixel_at(anchor, [64, 48]),
            "Wheel anchor moved"
        );
        self.send(PlatformInput::Pinch(PinchEvent {
            position,
            delta: 0.2,
            ..Default::default()
        }))?;
        let pinched = self.position()?;
        ensure!(pinched.scale > after.scale, "Pinch did not zoom");
        self.send(PlatformInput::MouseDown(MouseDownEvent {
            button: MouseButton::Left,
            click_count: 1,
            position,
            ..Default::default()
        }))?;
        let to = position + point(px(26.), px(18.));
        self.send(PlatformInput::MouseMove(MouseMoveEvent {
            position: to,
            pressed_button: Some(MouseButton::Left),
            ..Default::default()
        }))?;
        self.send(PlatformInput::MouseUp(MouseUpEvent {
            button: MouseButton::Left,
            click_count: 1,
            position: to,
            ..Default::default()
        }))?;
        let moved = self.position()?;
        ensure!(
            (moved.origin[0] - pinched.origin[0] - 26.).abs() < 0.05
                && (moved.origin[1] - pinched.origin[1] - 18.).abs() < 0.05,
            "Drag did not pan"
        );
        self.send(PlatformInput::MouseDown(MouseDownEvent {
            button: MouseButton::Left,
            click_count: 2,
            position: to,
            ..Default::default()
        }))?;
        self.send(PlatformInput::MouseUp(MouseUpEvent {
            button: MouseButton::Left,
            click_count: 2,
            position: to,
            ..Default::default()
        }))?;
        ensure!(
            (self.position()?.scale - 1.).abs() < 0.001,
            "Double click missed 1:1"
        );
        println!("Verified anchored wheel, pinch, pan and double click");
        Ok(())
    }

    async fn windows(&mut self) -> Result<()> {
        let primary: AnyWindowHandle = self.handle.into();
        for (key, settings) in if cfg!(target_os = "macos") {
            [("cmd-,", true), ("cmd-n", false)]
        } else {
            [("ctrl-,", true), ("ctrl-n", false)]
        } {
            self.key(key)?;
            let other = wait(self.cx, "another native window", |cx| {
                cx.windows().into_iter().find(|w| *w != primary)
            })
            .await?;
            frame(other, self.cx, "opening the secondary window").await?;
            if other.downcast::<Viewer>().is_some() == settings
                || self.cx.update(|cx| cx.windows().len()) != 2
            {
                bail!("Incorrect window count or kind for {key}");
            }
            if settings {
                self.shortcuts(other).await?;
            }
            press(
                other,
                self.cx,
                if settings {
                    "escape"
                } else if cfg!(target_os = "macos") {
                    "cmd-w"
                } else {
                    "ctrl-w"
                },
            )?;
            wait(self.cx, "closing secondary window", |cx| {
                (cx.windows().len() == 1).then_some(())
            })
            .await?;
            frame(primary, self.cx, "returning to the viewer").await?;
        }
        println!("Verified settings and secondary window lifecycle");
        Ok(())
    }

    async fn shortcuts(&mut self, window: AnyWindowHandle) -> Result<()> {
        use lumaview::command::Command;
        // Focus the Shortcuts tab, then move past Reset All to Open Image.
        for key in ["tab", "tab", "enter", "tab", "tab", "enter"] {
            press(window, self.cx, key)?;
            frame(window, self.cx, "keyboard navigation in Settings").await?;
        }
        // A navigation key and an existing binding must both leave capture active.
        for key in ["tab", "right"] {
            press(window, self.cx, key)?;
            frame(window, self.cx, "shortcut conflict checks").await?;
            ensure!(
                self.cx
                    .update(|cx| Preferences::get(cx).shortcuts.is_empty()),
                "Reserved or duplicate shortcut was saved"
            );
        }
        press(window, self.cx, "j")?;
        wait(self.cx, "shortcut assignment", |cx| {
            let shortcuts = &Preferences::get(cx).shortcuts;
            (Command::resolve("j", shortcuts) == Some(Command::Open)
                && Command::resolve("mod-o", shortcuts).is_none())
            .then_some(())
        })
        .await?;
        frame(window, self.cx, "shortcut assignment").await?;
        press(window, self.cx, "shift-tab")?;
        frame(window, self.cx, "selecting Reset All").await?;
        press(window, self.cx, "enter")?;
        wait(self.cx, "resetting shortcuts", |cx| {
            Preferences::get(cx).shortcuts.is_empty().then_some(())
        })
        .await?;
        println!("Verified shortcut conflicts, keyboard assignment and reset");
        Ok(())
    }
}
