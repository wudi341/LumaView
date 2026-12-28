#!/usr/bin/env python3
"""Reproduce the two-file TIFF observations on a disposable 24-bit X11 desktop."""
import argparse
import json
import os
from pathlib import Path
from statistics import mean
import subprocess
import sys
import tempfile
import time

from Xlib import X

ROOT = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(ROOT / "scripts"))
from bench_cold_x11 import portrait_visible
from bench_pair_x11 import check_programs, digest, order
from bench_x11 import CLOCK, Screen, elapsed_ms, memory, opened, until
from tool_env import run_local


def contrast(win):
    # Same 64 green samples as Screen.sharp. Retain the actual mean difference.
    size = win.get_geometry()
    row = win.get_image(size.width // 2 + 270, size.height // 2, 64, 1, X.ZPixmap, 0xffffffff)
    if not row or len(row.data) != 256:
        raise RuntimeError("Missing line samples")
    samples = row.data[1::4]
    return round(mean(abs(a-b) for a, b in zip(samples, samples[1:])), 3)


def visit(screen, program, portrait, large, work, dpi):
    env = {**os.environ, "XDG_CONFIG_HOME": str(work / "config"), "XDG_STATE_HOME": str(work / "state"),
           "GPUI_X11_SCALE_FACTOR": str(dpi)}
    env.pop("WAYLAND_DISPLAY", None)
    with opened(screen, program, portrait, env, ready=portrait_visible) as (proc, win, _, _):
        area = win.get_geometry()
        if (area.width, area.height) != (980 * dpi, 680 * dpi):
            raise RuntimeError("Unexpected physical viewport")
        until(proc, lambda: portrait.name in screen.name(win) and "1/2" in screen.name(win))
        time.sleep(.8)
        start = CLOCK()
        screen.key(win, "Right")
        until(proc, lambda: large.name in screen.name(win) and "2/2" in screen.name(win)
              and screen.has_photo(win, 0))
        switch = elapsed_ms(start)
        fit = contrast(win)
        if fit >= 85:
            raise RuntimeError("Unexpected fit detail")
        before = memory(proc.pid)
        screen.key(win, "1")
        time.sleep(2)
        detail = contrast(win)
        if not screen.has_photo(win, 0):
            raise RuntimeError("Incorrect center at actual size")
        after = memory(proc.pid)
        screen.key(win, "0")
        until(proc, lambda: screen.has_photo(win, 0) and contrast(win) < 85)
        time.sleep(.25)
        start = CLOCK()
        screen.key(win, "Left")
        until(proc, lambda: portrait.name in screen.name(win) and "1/2" in screen.name(win)
              and portrait_visible(win))
        back = elapsed_ms(start)
        return dict(scale=dpi, viewport=[area.width, area.height], switch_ms=switch, return_ms=back,
                    fit_contrast=fit, actual_contrast=detail, fit_mib=before, actual_mib=after)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("baseline", "candidate"):
        parser.add_argument("--" + key, type=Path, required=True)
        parser.add_argument("--" + key + "-sha256", required=True)
    args = parser.parse_args()
    programs = dict(A=args.baseline.resolve(strict=True), B=args.candidate.resolve(strict=True))
    hashes = dict(A=args.baseline_sha256, B=args.candidate_sha256)
    check_programs(programs, hashes)
    if hashes["A"] == hashes["B"]:
        parser.error("Supply different builds")
    screen = Screen()
    display = screen.root.get_geometry()
    if screen.windows() or display.width < 2100 or display.height < 1500:
        parser.error("Use a fresh dedicated display of at least 2100 x 1500")
    generator = ROOT / "target/release/examples/measure"
    with tempfile.TemporaryDirectory(prefix="lumaview-tiff-") as tmp:
        root = Path(tmp)
        for mode in ("portraits", "tiff"):
            subprocess.run([generator, root / mode, "--" + mode], check=True, timeout=120)
        folder = root / "tiff"
        portrait = (root / "portraits/4000x6000.tiff").rename(folder / "4000x6000.tiff")
        large = folder / "large.tiff"

        def images():
            if set(folder.iterdir()) != {portrait, large}:
                raise RuntimeError("Unexpected input directory")
            return {f.name: digest(f) for f in (portrait, large)}

        inputs = images()
        report = dict(program_sha256=hashes, input_sha256=inputs, passes={}, warmups={})
        for dpi in (1, 2):
            runs = report["passes"][dpi] = []
            warm = report["warmups"][dpi] = []
            for index, key in enumerate(["A", "B", *order(2)]):
                print(f"{dpi}x visit {index + 1}/10 {key}", file=sys.stderr, flush=True)
                check_programs(programs, hashes)
                row = visit(screen, programs[key], portrait, large, root / f"{dpi}-{index}", dpi)
                if images() != inputs:
                    raise RuntimeError("Image files changed")
                (warm if index < 2 else runs).append(dict(build=key, **row))
        check_programs(programs, hashes)
        print(json.dumps(report, indent=2, allow_nan=False))


if __name__ == "__main__":
    run_local(main)
