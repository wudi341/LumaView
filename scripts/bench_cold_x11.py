#!/usr/bin/env python3
"""Time isolated LumaView launches on Linux/X11, including cold file pages.

Only affects temporary copies of the executable and a generated JPEG. Requires
vmtouch for independent residency checks. Never flushes system-wide caches.
"""
import argparse
import json
import os
from pathlib import Path
import re
import shutil
from statistics import median
import subprocess
import tempfile

from bench_x11 import Screen, TARGET, opened


def copy(source, destination):
    with source.open("rb") as src, destination.open("xb") as dst:
        shutil.copyfileobj(src, dst)
        dst.flush()
        os.fsync(dst.fileno())


def resident_pages(path, evict):
    if evict:
        with path.open("rb") as file:
            os.posix_fadvise(file.fileno(), 0, 0, os.POSIX_FADV_DONTNEED)
    report = subprocess.check_output(["vmtouch", path], text=True, stderr=subprocess.STDOUT,
                                     env={**os.environ, "LC_ALL": "C"})
    match = re.search(r"Resident Pages:\s*(\d+)/(\d+)", report)
    if not match or int(match[2]) == 0 or (evict and int(match[1]) != 0):
        raise RuntimeError(f"File residency check failed. {report.strip()}")
    return [int(match[1]), int(match[2])]


def run(args, root):
    screen = Screen()
    if screen.windows():
        raise RuntimeError("Use a dedicated display with no other LumaView windows")
    binary = root / "lumaview"
    album = root / "album"
    album.mkdir()
    photo = album / "photo0.jpg"
    copy(args.binary, binary)
    binary.chmod(0o700)
    copy(args.fixtures / "browse/photo0.jpg", photo)
    env = dict(os.environ)
    env.pop("WAYLAND_DISPLAY", None)
    groups = {
        "cold_files_empty_shaders": [],
        "cold_files_reused_shaders": [],
        "reused_files_and_shaders": [],
    }
    for index in range(args.runs):
        env["MESA_SHADER_CACHE_DIR"] = str(root / f"mesa-{index}")
        for name, samples in groups.items():
            env["XDG_CONFIG_HOME"] = str(root / f"config-{index}-{name}")
            env["XDG_STATE_HOME"] = str(root / f"state-{index}-{name}")
            evict = name != "reused_files_and_shaders"
            pages = {"binary": resident_pages(binary, evict), "jpeg": resident_pages(photo, evict)}
            with opened(screen, binary, photo, env) as (_, _, mapped, visible):
                samples.append(dict(resident_and_total_pages=pages, map_ms=mapped, first_pixels_ms=visible))
    results = {
        name: {field: median(sample[field] for sample in samples)
               for field in ("map_ms", "first_pixels_ms")}
        for name, samples in groups.items()
    }
    return dict(page_bytes=os.sysconf("SC_PAGESIZE"), runs_per_group=args.runs,
                summary=results, samples=groups)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--fixtures", type=Path, required=True, help="1080p album from examples/measure")
    parser.add_argument("--binary", type=Path, default=TARGET / "lumaview")
    parser.add_argument("--runs", type=int, default=5)
    args = parser.parse_args()
    if args.runs < 1 or not shutil.which("vmtouch"):
        parser.error("Install vmtouch and use a positive number of runs")
    with tempfile.TemporaryDirectory(prefix="lumaview-cold-") as tmp:
        print(json.dumps(run(args, Path(tmp)), indent=2))


if __name__ == "__main__":
    from tool_env import run_local
    run_local(main)
