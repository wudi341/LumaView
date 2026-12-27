#!/usr/bin/env python3
"""Exercise the 10,000th image, wrap and live imports on an isolated X11 desktop."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time

from bench_x11 import CLOCK, TARGET, Screen, elapsed_ms, memory, opened, summary, until


def run(binary, root, cycles):
    screen = Screen()
    base = root / "fixtures"
    scans = json.loads(subprocess.check_output([TARGET / "examples/measure", base], timeout=120))
    directory = base / "scan"
    outside = root / "outside"
    outside.mkdir()
    # Mark only these temporary copies with distinct, decodable images.
    for number, marker in [(1, 0), (2, 1), (10000, 1)]:
        entry = directory / f"image{number}.jpg"
        entry.rename(outside / entry.name)
        shutil.copyfile(base / "browse" / f"photo{marker}.jpg", entry)

    def hashes():
        return {p.name: hashlib.sha256(p.read_bytes()).digest() for p in directory.iterdir()}

    initial = hashes()
    if len(initial) != 10000:
        raise RuntimeError("Missing directory entries")
    env = {**os.environ, "XDG_CONFIG_HOME": str(root / "cfg")}
    env.pop("WAYLAND_DISPLAY", None)
    measured = dict(binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),
                    initial_images=len(initial), burst=800, scan_us=scans["scan_us"])
    with opened(screen, binary, directory, env) as (proc, win, mapped, visible):
        def selected(number, index, total, marker):
            title = f"image{number}.jpg  ({index}/{total})"
            return screen.name(win).startswith(title) and screen.has_photo(win, marker)

        def step(key, number, marker):
            start = CLOCK()
            screen.key(win, key)
            until(proc, lambda: selected(number, number, 10000, marker))
            ms = elapsed_ms(start)
            time.sleep(.2)
            return ms

        until(proc, lambda: selected(1, 1, 10000, 0))
        measured.update(map_ms=mapped, first_pixels_ms=visible)
        time.sleep(.35)
        last, first = [], []
        for _ in range(cycles):
            last.append(step("End", 10000, 1))
            first.append(step("Right", 1, 0))
        measured.update(end_ms=summary(last), wrap_ms=summary(first), second_ms=step("Right", 2, 1))
        start = CLOCK()
        for n in range(800):
            shutil.copyfile(directory / "image4.jpg", directory / f"burst{n}.jpg")
        until(proc, lambda: selected(2, 802, 10800, 1))
        measured["insert_ms"] = elapsed_ms(start)
        time.sleep(.3)
        start = CLOCK()
        for n in range(800):
            (directory / f"burst{n}.jpg").rename(outside / f"burst{n}.jpg")
        until(proc, lambda: selected(2, 2, 10000, 1))
        measured["move_out_ms"] = elapsed_ms(start)
        time.sleep(.6)
        if not selected(2, 2, 10000, 1):
            raise AssertionError("Late update lost the selected file")
        measured.update(resident_mib=memory(proc.pid), final_selection=screen.name(win))
    if initial != hashes():
        raise AssertionError("The generated album changed")
    measured["verified_inputs"] = len(initial)
    return measured


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=TARGET / "lumaview")
    parser.add_argument("--cycles", type=int, default=8)
    args = parser.parse_args()
    if args.cycles < 1:
        parser.error("Choose at least one navigation cycle")
    with tempfile.TemporaryDirectory(prefix="lumaview-dir-") as tmp:
        print(json.dumps(run(args.binary, Path(tmp), args.cycles), ensure_ascii=False, indent=2))


if __name__ == "__main__":
    from tool_env import run_local
    run_local(main)
