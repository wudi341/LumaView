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
