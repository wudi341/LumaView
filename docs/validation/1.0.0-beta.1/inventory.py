"""Recreate this beta's dependency inventory with Python 3.11+ at the repository root."""
import csv
import json
from pathlib import Path
import subprocess
import sys
import tomllib


ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))
from notices import dependencies, notice_files


TARGETS = {
    "macos_arm64": "aarch64-apple-darwin",
    "windows_x86_64": "x86_64-pc-windows-msvc",
    "linux_x86_64": "x86_64-unknown-linux-gnu",
}


def metadata(*options):
    return json.loads(subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--locked", *options], cwd=ROOT))


def key(package):
    return package["name"], package["version"]


def generate():
    lock = tomllib.loads((ROOT / "Cargo.lock").read_text(encoding="utf-8"))
    if ("lumaview", "1.0.0-beta.1") not in {key(p) for p in lock["package"]}:
        raise ValueError("Run from the beta.1 checkout")
    packages = {key(p): p for p in metadata("--all-features")["packages"]}
    if len(packages) != len(lock["package"]) or set(packages) != {key(p) for p in lock["package"]}:
        raise ValueError("The package identities do not match Cargo.lock")
    normal = {column: {key(p) for p in dependencies(metadata("--filter-platform", target))}
              for column, target in TARGETS.items()}
    extra = json.loads((ROOT / "packaging/notices/index.json").read_text(encoding="utf-8"))
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(["crate_sha256", "crate", "version", "license_as_declared", *normal, "notice_origin"])
    for entry in sorted(lock["package"], key=key):
        name, version = key(entry)
        if name == "lumaview":
            continue
        if entry["source"] != "registry+https://github.com/rust-lang/crates.io-index":
            raise ValueError(f"Review non-registry source of {name}")
        package = packages[key(entry)]
        flags = [int(key(entry) in platform) for platform in normal.values()]
        origin = "outside normal graphs"
        if any(flags):
            origin = "crate"
            if not list(notice_files(package)):
                origin = "packaging/notices/" + extra[f"{name}@{version}"]["file"]
        writer.writerow([entry["checksum"], name, version, package["license"], *flags, origin])


if __name__ == "__main__":
    generate()
