//! OS integration kept separate from the GPUI view.

/// Prefer the chosen screen over a previous session's scale, especially
/// when opening on an external monitor. This is only a first-frame hint.
pub fn opening_scale(_bounds: gpui::Bounds<gpui::Pixels>, saved: Option<u32>) -> f32 {
    #[cfg(target_os = "macos")]
    if let Some(scale) = screen_scale(_bounds) {
        return scale;
    }
    #[cfg(target_os = "linux")]
    if std::env::var_os("WAYLAND_DISPLAY").is_none()
        && let Some(scale) = std::env::var("GPUI_X11_SCALE_FACTOR")
            .ok()
            .and_then(|value| value.parse::<f32>().ok())
            .filter(|scale| (0.5..=8.).contains(scale))
    {
        return scale;
    }
    saved
        .filter(|v| (500..=8000).contains(v))
        .map_or(1., |v| v as f32 / 1000.)
}

#[cfg(target_os = "macos")]
fn screen_scale(bounds: gpui::Bounds<gpui::Pixels>) -> Option<f32> {
    let screens = objc2_app_kit::NSScreen::screens(objc2::MainThreadMarker::new()?);
    let center = bounds.center();
    // GPUI uses top-left global coordinates. AppKit's origin is the
    // bottom-left corner of the screen that owns the main menu bar.
    let x = f64::from(f32::from(center.x));
    let y = screens.firstObject()?.frame().size.height - f64::from(f32::from(center.y));
    for index in 0..screens.count() {
        let screen = screens.objectAtIndex(index);
        let area = screen.frame();
        if x >= area.origin.x
            && x < area.origin.x + area.size.width
            && y >= area.origin.y
            && y < area.origin.y + area.size.height
        {
            return Some(screen.backingScaleFactor() as f32);
        }
    }
    None
}

/// Minimal X11 sessions may have no working XDG desktop portal. Only fall
/// back when it fails, never after the user cancels a system dialog.
#[cfg(target_os = "linux")]
pub fn gtk_picker(directory: bool) -> std::io::Result<Option<std::path::PathBuf>> {
    use std::{ffi::OsString, io, os::unix::ffi::OsStringExt, process::Command};
    for program in ["zenity", "yad"] {
        let mut command = Command::new(program);
        command.arg("--file-selection").arg("--title=LumaView");
        if directory {
            command.arg("--directory");
        }
        let output = match command.output() {
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            other => other?,
        };
        if matches!(output.status.code(), Some(1 | 252)) {
            return Ok(None);
        }
        if output.status.success() {
            let mut bytes = output.stdout;
            if bytes.last() == Some(&b'\n') {
                bytes.pop();
            }
            if !bytes.is_empty() {
                return Ok(Some(OsString::from_vec(bytes).into()));
            }
        }
    }
    Err(io::Error::other("No file picker available"))
}

/// Finder sends percent-encoded file URLs even before application launch
/// completes. Never hand a remote URI to the renderer or to an HTTP client.
pub fn local_url(value: &str) -> Option<std::path::PathBuf> {
    let parsed = url::Url::parse(value).ok()?;
    if parsed.scheme() != "file" || parsed.host_str().is_some() {
        return None;
    }
    parsed.to_file_path().ok()
}

/// Prefer the native clipboard. Some Wayland compositors offer the basic
/// data device but neither of the data-control protocols used by arboard.
pub fn write_image(buffer: image::RgbaImage) -> anyhow::Result<()> {
    #[cfg(target_os = "linux")]
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        return native_image(arboard::ImageData {
            width: buffer.width() as usize,
            height: buffer.height() as usize,
            bytes: buffer.as_raw().as_slice().into(),
        })
        .or_else(|_| wayland_image(&buffer));
    }
    native_image(arboard::ImageData {
        width: buffer.width() as usize,
        height: buffer.height() as usize,
        bytes: buffer.into_raw().into(),
    })
}

// Keep the native clipboard owner alive for X11 selection requests.
fn native_image(data: arboard::ImageData<'_>) -> anyhow::Result<()> {
    use std::sync::Mutex;
    static CLIPBOARD: Mutex<Option<arboard::Clipboard>> = Mutex::new(None);
    let mut guard = CLIPBOARD
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    if guard.is_none() {
        *guard = Some(arboard::Clipboard::new()?);
    }
    let clipboard = guard
        .as_mut()
        .ok_or_else(|| anyhow::anyhow!("Clipboard unavailable"))?;
    clipboard.set_image(data)?;
    Ok(())
}

#[cfg(target_os = "linux")]
fn wayland_image(buffer: &image::RgbaImage) -> anyhow::Result<()> {
    use anyhow::{Context as _, ensure};
    use image::{
        ImageEncoder,
        codecs::png::{CompressionType, FilterType, PngEncoder},
    };
    use std::process::{Command, Stdio};

    let mut child = Command::new("wl-copy")
        .args(["--type", "image/png"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("No Wayland clipboard helper")?;
    let written = (|| -> anyhow::Result<()> {
        let pipe = child.stdin.take().context("Missing clipboard pipe")?;
        PngEncoder::new_with_quality(pipe, CompressionType::Fast, FilterType::Sub).write_image(
            buffer,
            buffer.width(),
            buffer.height(),
            image::ExtendedColorType::Rgba8,
        )?;
        Ok(())
    })();
    // Reap the foreground helper even on a broken pipe. wl-copy owns the
    // selection in its own process after successfully reading the image.
    if written.is_err() {
        let _ = child.kill();
    }
    let status = child.wait()?;
    written?;
    ensure!(status.success(), "Wayland rejected the clipboard image");
    Ok(())
}

/// Some X11 WMs ignore initial coordinates without USPosition, which GPUI
/// does not set. Request the saved *client* origin once, after mapping, with
/// EWMH StaticGravity. On Wayland placement belongs to the compositor.
#[cfg(target_os = "linux")]
pub fn restore_position(window: &gpui::Window, bounds: gpui::WindowBounds) {
    use gpui::AppContext;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let gpui::WindowBounds::Windowed(saved) = bounds else {
        return;
    };
    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };
    let RawWindowHandle::Xcb(handle) = handle.as_raw() else {
        return;
    };
    let id = handle.window.get();
    window.on_next_frame(move |window, cx| {
        let dpi = window.scale_factor();
        let x = (f32::from(saved.origin.x) * dpi).round() as i32;
        let y = (f32::from(saved.origin.y) * dpi).round() as i32;
        cx.background_spawn(async move {
            let _ = request_origin(id, x, y);
        })
        .detach();
    });
}

#[cfg(target_os = "linux")]
fn request_origin(window: u32, x: i32, y: i32) -> anyhow::Result<()> {
    use x11rb::{
        connection::Connection,
        protocol::xproto::{ClientMessageEvent, ConnectionExt, EventMask},
    };
    let (connection, _) = x11rb::connect(None)?;
    let root = connection.get_geometry(window)?.reply()?.root;
    let kind = connection
        .intern_atom(false, b"_NET_MOVERESIZE_WINDOW")?
        .reply()?
        .atom;
    let flags = 10 | (1 << 8) | (1 << 9) | (1 << 12);
    let message = ClientMessageEvent::new(32, window, kind, [flags, x as u32, y as u32, 0, 0]);
    connection
        .send_event(
            false,
            root,
            EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
            message,
        )?
        .check()?;
    connection.flush()?;
    Ok(())
}

#[cfg(target_os = "linux")]
pub fn icon() -> Option<std::sync::Arc<image::RgbaImage>> {
    use std::sync::{Arc, LazyLock};
    static ICON: LazyLock<Option<Arc<image::RgbaImage>>> = LazyLock::new(|| {
        image::load_from_memory_with_format(
            include_bytes!("../assets/lumaview-192.png"),
            image::ImageFormat::Png,
        )
        .ok()
        .map(|image| Arc::new(image.into_rgba8()))
    });
    ICON.clone()
}

#[cfg(test)]
mod tests {
    use super::local_url;
    #[test]
    fn only_local_files_are_accepted() {
        assert!(local_url("https://example.org/a.jpg").is_none());
        assert!(local_url("file://example.org/a.jpg").is_none());
        let input = if cfg!(windows) {
            "file:///C:/a%20b.png"
        } else {
            "file:///a%20b.png"
        };
        assert!(local_url(input).is_some_and(|p| p.ends_with("a b.png")));
    }
}
