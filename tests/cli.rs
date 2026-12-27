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

#[test]
fn feature_report_reflects_the_actual_build_without_a_display() {
    let output = Command::new(env!("CARGO_BIN_EXE_lumaview"))
        .arg("--build-info")
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .output()
        .expect("run local CLI");
    assert!(output.status.success());
    let report = String::from_utf8(output.stdout).expect("UTF-8 build info");
    assert_eq!(
        report.lines().collect::<Vec<_>>(),
        [
            format!("LumaView {}", env!("CARGO_PKG_VERSION")),
            format!("os={}", std::env::consts::OS),
            format!("arch={}", std::env::consts::ARCH),
            format!("heic={}", cfg!(feature = "heic")),
            format!("native-session={}", cfg!(feature = "native-session")),
            format!("runtime-shaders={}", cfg!(feature = "runtime-shaders")),
        ]
    );
}
