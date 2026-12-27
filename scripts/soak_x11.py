#!/usr/bin/env python3
"""Exercise eviction and navigation on a dedicated X11 desktop.

Create the source fixtures with the release measure example. This program
only reads them, then navigates a fresh temporary album of separate files.
"""
import argparse
import json
import os
from pathlib import Path
import shutil
import tempfile
import time

from bench_x11 import CLOCK, Screen, TARGET, elapsed_ms, memory, opened, summary, until


def run(args, root):
    screen = Screen()
    album = root / "gallery"
    album.mkdir()
    for index in range(240):
        source = args.fixtures / "browse" / f"photo{index % 24}.jpg"
        shutil.copyfile(source, album / f"scene{index}.jpg")
    config = root / "LumaView"
    config.mkdir()
    (config / "settings.toml").write_text(f"cache_mib={args.cache_mib}\n", encoding="utf-8")
    env = {**os.environ, "XDG_CONFIG_HOME": str(root)}
    env.pop("WAYLAND_DISPLAY", None)
    with opened(screen, args.binary, album, env) as (process, win, _, _):
        size = win.get_geometry()
        time.sleep(.55)
        elapsed, snapshots = [], []
        for step in range(1, args.steps + 1):
            before = CLOCK()
            screen.key(win, "Right")
            until(process, lambda: screen.has_photo(win, step)
                  and screen.name(win).startswith(f"scene{step % 240}.jpg "))
            elapsed.append(elapsed_ms(before))
            time.sleep(args.dwell)
            if step % 60 == 0:
                snapshots.append({"step": step, **memory(process.pid)})
        time.sleep(2)
        times = summary(elapsed)
        return dict(n=args.steps, files=240, window_pixels=[size.width, size.height], cache_mib=args.cache_mib, dwell_s=args.dwell,
                    snapshots=snapshots, post_2s_mib=memory(process.pid),
                    median_ms=times["median"], p95_ms=times["p95"], max_ms=max(elapsed))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=TARGET / "lumaview")
    parser.add_argument("--fixtures", type=Path, required=True)
    parser.add_argument("--cache-mib", type=int, default=64)
    parser.add_argument("--steps", type=int, default=1200)
    parser.add_argument("--dwell", type=float, default=.055)
    args = parser.parse_args()
    if not 32 <= args.cache_mib <= 1024 or args.steps < 1 or args.dwell < 0:
        parser.error("Use a cache of 32 to 1024 MiB, a positive step count and nonnegative dwell")
    with tempfile.TemporaryDirectory(prefix="lumaview-soak-") as tmp:
        print(json.dumps(run(args, Path(tmp)), indent=2))


if __name__ == "__main__":
    from tool_env import run_local
    run_local(main)
