#!/usr/bin/env python3
"""Time isolated LumaView launches on Linux/X11, including cold file pages.

Only affects temporary copies of the executable and a generated image. Requires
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

from Xlib import X

from bench_pair_x11 import cold_fixture
from bench_x11 import Screen, TARGET, memory, opened


def portrait_visible(window):
    """The two source markers must be at their rotated fit coordinates."""
    size = window.get_geometry()
    scale = min(size.width / 4000, size.height / 6000, 1.)
    for side, expected in [(1, (62, 56, 220)), (-1, (138, 190, 32))]:
        x = round(size.width / 2 + side * 4000 * scale / 6)
        y = round(size.height / 2 - side * 6000 * scale / 4)
        pixel = window.get_image(x, y, 1, 1, X.ZPixmap, 0xffffffff)
        if not pixel or any(abs(a - b) > 12 for a, b in zip(pixel.data[:3], expected)):
            return False
    return True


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
    source = cold_fixture(args.fixtures, args.portrait, args.chart) or args.fixtures / "browse/photo0.jpg"
    image_format = args.portrait or args.chart or "jpeg"
    if source.is_symlink() or not source.is_file():
        raise ValueError("Expected a regular image from measure")
    if args.chart:
        with source.open("rb") as f:
            prefix = f.read(8)
        signatures = {"png": (b"\x89PNG\r\n\x1a\n",), "tiff": (b"II*\0", b"MM\0*")}
        if not prefix.startswith(signatures[args.chart]):
            raise ValueError("The chart does not match the selected format")
    photo = album / source.name
    copy(args.binary, binary)
    binary.chmod(0o700)
    copy(source, photo)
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
            pages = {"binary": resident_pages(binary, evict), image_format: resident_pages(photo, evict)}
            ready = portrait_visible if args.portrait else None
            with opened(screen, binary, photo, env, ready=ready) as (proc, _, mapped, visible):
                samples.append(dict(resident_and_total_pages=pages, map_ms=mapped, first_pixels_ms=visible,
                                    peak_to_first_pixels_mib=memory(proc.pid)["VmHWM"]))
    results = {
        name: {field: median(sample[field] for sample in samples)
               for field in ("map_ms", "first_pixels_ms")}
        for name, samples in groups.items()
    }
    return dict(page_bytes=os.sysconf("SC_PAGESIZE"), runs_per_group=args.runs, image_format=image_format,
                summary=results, samples=groups)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--fixtures", type=Path, required=True, help="Fresh gallery from examples/measure")
    image = parser.add_mutually_exclusive_group()
    image.add_argument("--portrait", choices=("tiff", "webp"), help="Check both markers from measure --portraits")
    image.add_argument("--chart", choices=("png", "tiff"), help="Check the center mark from measure --png or --tiff")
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
