#!/usr/bin/env python3
"""Measure large-photo navigation in an isolated X11 display with XTEST."""
import argparse
import json
import os
from pathlib import Path
import tempfile
import time

from bench_x11 import CLOCK, Screen, TARGET, elapsed_ms, memory, opened, summary, ticks, until


def run(args, root):
    album = args.fixtures / "browse"
    photos = list(album.glob("photo*.jpg"))
    count = len(photos)
    if count < 4 or count % 2 or not all((album / f"photo{i}.jpg").is_file() for i in range(count)):
        raise ValueError("Use the even-sized browse album from the release measure example")
    config = root / "LumaView"
    config.mkdir()
    (config / "settings.toml").write_text(f"prefetch={str(not args.no_prefetch).lower()}\n",
                                          encoding="utf-8")
    env = {**os.environ, "XDG_CONFIG_HOME": str(root)}
    env.pop("WAYLAND_DISPLAY", None)
    screen = Screen()
    with opened(screen, args.binary, album / "photo0.jpg", env) as (proc, win, mapped, first):
        def visible(index):
            return (screen.name(win).startswith(f"photo{index}.jpg ")
                    and screen.has_photo(win, index))

        until(proc, lambda: f"1/{count})" in screen.name(win))
        time.sleep(.8)
        initial = memory(proc.pid)
        cpu = ticks(proc.pid)
        durations = []
        index = 0
        for _ in range(args.steps or count):
            start = CLOCK()
            screen.key(win, "Right")
            index = (index + 1) % count
            until(proc, lambda: visible(index))
            durations.append(elapsed_ms(start))
            time.sleep(args.dwell)
        after = memory(proc.pid)
        seconds = (ticks(proc.pid) - cpu) / os.sysconf("SC_CLK_TCK")
        # An odd number of keys makes the final marker different from the original.
        for _ in range(7):
            screen.key(win, "Left")
            index = (index - 1) % count
            time.sleep(.015)
        until(proc, lambda: visible(index))
        time.sleep(.8)
        if not visible(index):
            raise RuntimeError("A superseded decode changed the final selection")
        size = win.get_geometry()
        return dict(files=count, window_pixels=[size.width, size.height],
                    dwell_s=args.dwell, prefetch=not args.no_prefetch,
                    mapped_ms=mapped, first_ms=first, initial_mib=initial,
                    next_ms=summary(durations), navigation_cpu_s=seconds,
                    after_navigation_mib=after, after_reverse_burst_mib=memory(proc.pid),
                    final_file=f"photo{index}.jpg")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=TARGET / "lumaview")
    parser.add_argument("--fixtures", type=Path, required=True)
    parser.add_argument("--dwell", type=float, default=.45)
    parser.add_argument("--steps", type=int)
    parser.add_argument("--no-prefetch", action="store_true")
    args = parser.parse_args()
    if args.dwell < 0 or (args.steps is not None and args.steps < 1):
        parser.error("Use a positive number of steps and a nonnegative dwell interval")
    with tempfile.TemporaryDirectory(prefix="lumaview-large-") as tmp:
        print(json.dumps(run(args, Path(tmp)), indent=2))


if __name__ == "__main__":
    main()
