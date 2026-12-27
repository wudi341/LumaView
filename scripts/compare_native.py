#!/usr/bin/env python3
"""Compare two packages on a single desktop, using a verified private v0.5.7 archive."""
import argparse
import hashlib
import io
import json
import os
from pathlib import Path
import platform
from statistics import median
import subprocess
import tarfile
import tempfile
import zipfile

from bench_native import OS, ROOT, measure

REFERENCE = "fc56557cd94f928a780e2e28459853d0aab94e8f"
RELEASE = "f0e4943f394eaa97cada16a9b0f38b88fdc536eb"
ARCH = {"Darwin": "macos-arm64", "Windows": "windows-x86_64", "Linux": "linux-x86_64"}


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def unpack(archive, root, *, release=False):
    # Never execute a file just because its name or inner checksum matches.
    # The trusted outer ZIP hash was recorded with the original build.
    version, revision = ("1.0.0", RELEASE) if release else ("0.5.7", REFERENCE)
    record = "v1.0.0-f0e4943" if release else "v0.5.7"
    name = f"LumaView-{ARCH[OS]}-{revision}.zip"
    hashes = (ROOT / f"docs/builds/{record}-SHA256SUMS.txt").read_text(encoding="utf-8")
    expected, = [line.split()[0] for line in hashes.splitlines() if line.split()[-1] == name]
    if digest(archive) != expected:
        raise ValueError(f"Incorrect SHA-256 for {name}")
    root.mkdir()
    with zipfile.ZipFile(archive) as package:
        if OS == "Darwin":
            app = root / "baseline.app.zip"
            app.write_bytes(package.read(f"LumaView-{version}-macos-arm64.app.zip"))
            subprocess.run(["ditto", "-x", "-k", app, root], check=True, timeout=30)
            bundle = root / "LumaView.app"
            subprocess.run(["codesign", "--verify", "--strict", bundle], check=True, timeout=30)
            return bundle / "Contents/MacOS/LumaView"
        if OS == "Windows":
            binary = root / "LumaView.exe"
            binary.write_bytes(package.read(binary.name))
        else:
            binary = root / "lumaview"
            folder = f"LumaView-{version}-linux-x86_64"
            data = package.read(f"{folder}.tar.gz")
            with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as files:
                with files.extractfile(f"{folder}/bin/lumaview") as program:
                    binary.write_bytes(program.read())
            binary.chmod(0o700)
        return binary


def compare(old, new, root, *, repeat_4k=False):
    album = root / "photos"
    generator = ROOT / "target/release/examples" / ("measure.exe" if OS == "Windows" else "measure")
    subprocess.run([generator, album, "--native"], timeout=120, check=True)
    binaries = {"baseline": old, "candidate": new}
    block = ["baseline", "candidate", "candidate", "baseline"]
    result = dict(system=OS, machine=platform.machine(), revision=os.environ.get("GITHUB_SHA"),
                  baseline_revision=REFERENCE, order=block * 4,
                  sha256={name: digest(path) for name, path in binaries.items()}, photos={})
    sizes = ("1920x1080", "3840x2160", "8192x5462")
    if repeat_4k:
        # Keep the original two binaries and photo. Alternate ABBA and BAAB
        # blocks so each program appears first and last equally often.
        prior = ROOT / f"docs/benchmarks/v1.0.0-f0e4943-{ARCH[OS]}-comparison.json"
        original = json.loads(prior.read_text(encoding="utf-8"))
        if (result["sha256"] != original["sha256"]
                or digest(album / "3840x2160.jpg") != original["photos"]["3840x2160"]["sha256"]):
            raise ValueError("The programs and 4K photo must match the original measurement")
        result.update(harness_revision=result["revision"], revision=RELEASE,
                      order=(block + ["candidate", "baseline", "baseline", "candidate"]) * 16)
        sizes = ("3840x2160",)
    for size in sizes:
        photo = album / f"{size}.jpg"
        first = digest(photo)
        samples = {name: [] for name in binaries}
        for name in result["order"]:
            samples[name].append(measure(binaries[name], photo, legacy=name == "baseline"))
        if first != digest(photo):
            raise RuntimeError("An input JPEG changed during comparison")
        result["photos"][size] = dict(sha256=first, samples=samples)
        for name, rows in samples.items():
            print(f"{name} {size}, {len(rows)} fresh processes, "
                  f"frame median {median(r['frame_ms'] for r in rows):.1f} ms, "
                  f"peak memory median {median(r['peak_mib'] for r in rows):.2f} MiB", flush=True)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", type=Path, required=True)
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument("--binary", type=Path, help="Current application for a three-size comparison")
    source.add_argument("--repeat-4k", type=Path, metavar="F0E4943_ZIP",
                        help="Recheck 4K with the exact archived 1.0.0 application, 64 launches per version")
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="lumaview-compare-") as tmp:
        root = Path(tmp)
        old = unpack(args.archive, root / "old")
        new = (unpack(args.repeat_4k, root / "new", release=True)
               if args.repeat_4k else args.binary.resolve(strict=True))
        result = compare(old, new, root, repeat_4k=args.repeat_4k is not None)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    from tool_env import run_local
    run_local(main)
