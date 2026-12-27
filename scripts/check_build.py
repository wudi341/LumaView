#!/usr/bin/env python3
"""Check the actual local binary before putting it in a distribution package."""
from pathlib import Path
import platform
import re
import subprocess
import sys


ROOT = Path(__file__).resolve().parents[1]
TARGETS = {
    "Windows": ("windows", "x86_64", "x86_64-pc-windows-msvc"),
    "Darwin": ("macos", "aarch64", "aarch64-apple-darwin"),
    "Linux": ("linux", "x86_64", "x86_64-unknown-linux-gnu"),
}


def package_version():
    manifest = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    versions = re.findall(r'^version = "(\d+\.\d+\.\d+(?:-beta\.[1-9]\d*)?)"$', manifest, re.M)
    if len(versions) != 1:
        raise ValueError("Expected one stable or beta version in Cargo.toml")
    return versions[0]


def check_report(report, system):
    os_name, arch, _ = TARGETS[system]
    lines = report.splitlines()
    if lines[:5] != [f"LumaView {package_version()}", f"os={os_name}", f"arch={arch}",
                     "heic=false", "native-session=false"]:
        raise ValueError("Wrong version, architecture or features for the distribution binary")
    if len(lines) != 6 or lines[5] not in ("runtime-shaders=true", "runtime-shaders=false"):
        raise ValueError("Unexpected feature report")
    if system != "Darwin" and lines[5] == "runtime-shaders=true":
        raise ValueError("Only macOS packages may use runtime Metal shaders")


def check_notices(text, system):
    host = TARGETS[system][2]
    if not text.startswith(f"LumaView · Third-party notices · {host}\n"):
        raise ValueError(f"Missing notices for {host}")
    for term in ("option-ext 0.2.0 MPL-2.0", "MPL-2.0 source", "pub trait OptionExt",
                 "heifer-av1-dec ", "gpui 0.3.0 Apache-2.0", "Unicode-3.0"):
        if term not in text:
            raise ValueError(f"Missing attribution for {term}")
    if "heifer-hevc-dec " in text:
        raise ValueError("Unexpected optional HEVC decoder in distribution notices")
    if system == "Linux":
        # An older graph also contained the fixed transport *alongside*
        # an affected second version. Check every notice heading.
        if re.findall(r"^zbus (\S+) ", text, flags=re.M) != ["6.9.0"]:
            raise ValueError("Expected a single reviewed Linux zbus 6.9.0 notice")
        for term in ("The FreeType Project", "blur.xml", "GNU LESSER GENERAL PUBLIC LICENSE",
                     "LumaView source tree: platform/linux/accesskit_unix",
                     "LumaView source tree: platform/linux/ashpd", "The AccessKit Authors",
                     "ashpd 0.14.3 MIT"):
            if term not in text:
                raise ValueError(f"Missing Linux attribution for {term}")


def main(binary):
    system = platform.system()
    binary = Path(binary).resolve(strict=True)
    version = subprocess.check_output([binary, "--version"], timeout=15, encoding="utf-8")
    if version.strip() != f"LumaView {package_version()}":
        raise ValueError("Package version does not match the tested program")
    output = subprocess.check_output([binary, "--build-info"], timeout=15, encoding="utf-8")
    check_report(output, system)
    check_notices((ROOT / "target/THIRD-PARTY-NOTICES.txt").read_text(encoding="utf-8"), system)
    if "Rust Standard Library" not in (ROOT / "target/RUST-COPYRIGHT.html").read_text(encoding="utf-8"):
        raise ValueError("Missing standard library notices")
    if not (ROOT / "LICENSE").read_text(encoding="utf-8").startswith("MIT License\n"):
        raise ValueError("Missing LumaView license")
    if (ROOT / "QUICKSTART.md").read_text(encoding="utf-8").splitlines()[0] != f"# LumaView {package_version()}":
        raise ValueError("Update the quick start guide before packaging")
    print(output.strip())


if __name__ == "__main__":
    from tool_env import run_local
    run_local(main, sys.argv[1])
