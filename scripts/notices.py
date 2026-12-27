#!/usr/bin/env python3
"""Assemble license texts from the same locked graph as the desktop binary."""
import argparse
import json
from pathlib import Path
import shutil
import subprocess
from xml.etree import ElementTree


ROOT = Path(__file__).resolve().parents[1]
NOTICES = ROOT / "packaging/notices"
LOCAL = {
    ("accesskit_unix", "0.22.1+lumaview.1"): "platform/linux/accesskit_unix",
    ("ashpd", "0.13.13+lumaview.1"): "platform/linux/ashpd",
}
CRATES_IO = "registry+https://github.com/rust-lang/crates.io-index"
NESTED = {
    "regex-syntax": ["src/unicode_tables/LICENSE-UNICODE"],
    "tracing-core": ["src/spin/LICENSE"],
    "wayland-protocols": ["protocols/COPYING"],
    "wayland-protocols-plasma": [
        "plasma-wayland-protocols/COPYING.LIB",
        "plasma-wayland-protocols/src/protocols/blur.xml",
    ],
    "freetype-sys": [
        "freetype2/docs/FTL.TXT", "freetype2/src/bdf/README", "freetype2/src/pcf/README",
    ],
}


def cargo_metadata(features=()):
    version = subprocess.check_output(["rustc", "-vV"], text=True)
    host = next(line.split()[1] for line in version.splitlines() if line.startswith("host:"))
    command = ["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", host]
    if features:
        command += ["--features", ",".join(features)]
    data = subprocess.check_output(command)
    return host, json.loads(data)


def dependencies(tree):
    packages = {p["id"]: p for p in tree["packages"]}
    nodes = {p["id"]: p for p in tree["resolve"]["nodes"]}
    root = tree["resolve"]["root"]
    pending = [root]
    included = set()
    while pending:
        current = pending.pop()
        if current in included:
            continue
        included.add(current)
        for dep in nodes[current]["deps"]:
            if any(item["kind"] is None for item in dep["dep_kinds"]):
                pending.append(dep["pkg"])
    return sorted((packages[key] for key in included if key != root),
                  key=lambda p: (p["name"], p["version"]))


def local_source(package):
    """Recognize reviewed adapters without printing a build machine's paths."""
    path = LOCAL.get((package["name"], package["version"]))
    if not path or Path(package["manifest_path"]).resolve() != ROOT / path / "Cargo.toml":
        raise ValueError(f"Review local dependency {package['name']} before packaging")
    return path


def notice_files(package):
    root = Path(package["manifest_path"]).parent
    files = set()
    for entry in root.iterdir():
        name = entry.name.upper()
        if name.startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT")):
            if entry.is_dir():
                files.update(f for f in entry.iterdir() if f.is_file())
            elif entry.is_file():
                files.add(entry)
    if package["license_file"]:
        path = root / package["license_file"]
        if path.is_file():
            files.add(path)
    for path in sorted(files):
        if path.is_symlink() or not path.resolve().is_relative_to(root.resolve()):
            raise ValueError(f"Unsafe license file for {package['name']}")
        text = path.read_text(encoding="utf-8").strip()
        if not text:
            raise ValueError(f"Empty license file for {package['name']}")
        yield path.relative_to(root), text


def supplemental(package):
    """Include terms not visible in the crate's SPDX field or top-level files."""
    root = Path(package["manifest_path"]).parent
    name = package["name"]
    for path in NESTED.get(name, ()):
        yield path, (root / path).read_text(encoding="utf-8")
    if name == "option-ext" and package["version"] == "0.2.0":
        # Supply the unmodified Source Code Form offline as well as the exact upstream URL.
        yield "MPL-2.0 source", (
            "This component remains available under the Mozilla Public License 2.0.\n"
            "https://static.crates.io/crates/option-ext/option-ext-0.2.0.crate\n"
            "SHA-256 04744f49eae99ab78e0d5c0b603ab218f515ea8cfe5a456d7629ad883a3b6e7d\n"
            "The following files reproduce its unmodified source. Use Cargo.toml.orig as Cargo.toml."
        )
        for path in ["Cargo.toml.orig", "README.md", "src/lib.rs", "src/impl.rs"]:
            yield path, (root / path).read_text(encoding="utf-8")
    elif package["license"] == "MPL-2.0":
        raise ValueError(f"Review source distribution for {name} {package['version']}")
    if name == "self_cell":
        yield "License choice", "LumaView uses this crate under Apache-2.0."
    if name == "freetype-sys":
        yield "FreeType License", ("Portions of this software are copyright © 2023 The FreeType "
                                  "Project (www.freetype.org). All rights reserved.")
        header = (root / "freetype2/src/gzip/zlib.h").read_text(encoding="utf-8")
        yield "FreeType bundled zlib", header[:header.index("*/") + 2]
    if name == "wayland-protocols":
        # The XML files carry separate contributor attributions.
        for path in sorted((root / "protocols").rglob("*.xml")):
            text = ElementTree.parse(path).findtext("copyright")
            if text:
                yield path.relative_to(root), text.strip()


def render(rows, host, out):
    extra = json.loads((NOTICES / "index.json").read_text(encoding="utf-8"))
    print(f"LumaView · Third-party notices · {host}\n", file=out)
    print("The MIT license for LumaView does not replace the terms below.", file=out)
    print("See RUST-COPYRIGHT.html for the Rust standard library.\n", file=out)
    for package in rows:
        name = package["name"]
        version = package["version"]
        key = f"{name}@{version}"
        print("=" * 72, file=out)
        print(name, version, package["license"] or "See license file", file=out)
        if package["source"] is None:
            print("LumaView source tree:", local_source(package), file=out)
            if name == "accesskit_unix":
                print("Modified for zbus 6, derived from accesskit_unix 0.22.1 under MIT.", file=out)
                print("https://crates.io/crates/accesskit_unix/0.22.1", file=out)
            else:
                print("LumaView portal adapter. See the separate ashpd 0.14.3 entry.", file=out)
        elif package["source"] == CRATES_IO:
            print(f"https://crates.io/crates/{name}/{version}", file=out)
        else:
            raise ValueError(f"Review source of {key} before packaging")
        if package["repository"]:
            print(package["repository"], file=out)
        files = list(notice_files(package))
        if not files:
            record = extra.get(key)
            if not record:
                raise ValueError(f"Missing upstream notice for {key}. Review before packaging.")
            print(record["url"], file=out)
            path = NOTICES / record["file"]
            files.append((path.name, path.read_text(encoding="utf-8")))
            if record["file"] == "objc2.txt":
                print("Authors listed in the manifest:", ", ".join(package["authors"]), file=out)
                files.append(("MIT terms", (NOTICES / "mit-terms.txt").read_text(encoding="utf-8")))
        files.extend(supplemental(package))
        for path, text in files:
            if not text.strip():
                raise ValueError(f"Empty notice for {key} at {path}")
            print(f"\n{path}\n{text}\n", file=out)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", type=Path)
    parser.add_argument("--features", action="append", default=[])
    args = parser.parse_args()
    host, tree = cargo_metadata(args.features)
    rows = dependencies(tree)
    destination = args.destination
    destination.parent.mkdir(parents=True, exist_ok=True)
    sysroot = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip())
    library = sysroot / "share/doc/rust/COPYRIGHT-library.html"
    if not library.is_file():
        raise SystemExit("Use a Rust Stable toolchain with the standard library copyright file.")
    temporary = destination.with_suffix(".part")
    with temporary.open("w", encoding="utf-8", newline="\n") as out:
        render(rows, host, out)
    shutil.copyfile(library, destination.with_name("RUST-COPYRIGHT.html"))
    temporary.replace(destination)
    print(f"Collected notices for {len(rows)} normal dependencies on {host} and the Rust standard library.")


if __name__ == "__main__":
    from tool_env import run_local
    run_local(main)
