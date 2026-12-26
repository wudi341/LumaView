//! OS integration kept separate from the GPUI view.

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
