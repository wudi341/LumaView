#![cfg(feature = "desktop")]

use std::process::Command;

#[test]
fn help_and_version_do_not_require_a_display() {
    for (flag, expected) in [
        ("--version", concat!("LumaView ", env!("CARGO_PKG_VERSION"))),
        ("--help", "Usage: lumaview"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_lumaview"))
            .arg(flag)
            .env_remove("DISPLAY")
            .env_remove("WAYLAND_DISPLAY")
            .output()
            .expect("run local CLI");
        assert!(output.status.success());
        assert!(String::from_utf8_lossy(&output.stdout).contains(expected));
    }
}
