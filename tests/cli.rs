#![cfg(feature = "desktop")]

use std::process::Command;

fn viewer() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_lumaview"));
    for key in [
        "DISPLAY",
        "WAYLAND_DISPLAY",
        "GH_TOKEN",
        "GITHUB_TOKEN",
        "GH_ENTERPRISE_TOKEN",
        "GITHUB_ENTERPRISE_TOKEN",
        "GIT_ASKPASS",
        "ACTIONS_RUNTIME_TOKEN",
        "ACTIONS_ID_TOKEN_REQUEST_TOKEN",
        "CARGO_REGISTRY_TOKEN",
    ] {
        command.env_remove(key);
    }
    command
}

#[test]
fn help_and_version_do_not_require_a_display() {
    for (flag, expected) in [
        ("--version", concat!("LumaView ", env!("CARGO_PKG_VERSION"))),
        ("--help", "Usage: lumaview"),
    ] {
        let output = viewer().arg(flag).output().expect("run local CLI");
        assert!(output.status.success());
        assert!(String::from_utf8_lossy(&output.stdout).contains(expected));
    }
}

#[test]
fn feature_report_reflects_the_actual_build_without_a_display() {
    let output = viewer()
        .arg("--build-info")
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
