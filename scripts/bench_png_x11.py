#!/usr/bin/env python3
"""Time the large PNG from the measure example on a private X11 desktop."""
import argparse
import json
import os
from pathlib import Path
import tempfile
import time

from bench_x11 import CLOCK, Screen, TARGET, elapsed_ms, memory, opened, until


def measure(args, screen, env):
    with opened(screen, args.binary, args.album / "large.png", env) as (proc, win, mapped, first):
        time.sleep(.65)
        fit = memory(proc.pid)
        before = CLOCK()
        screen.key(win, "1")
        try:
            until(proc, lambda: screen.sharp(win), timeout=args.timeout)
            sharp = elapsed_ms(before)
        except TimeoutError:
            sharp = None
        time.sleep(.65)
        return dict(map_ms=mapped, first_pixels_ms=first, fit_mib=fit, sharp_ms=sharp,
                    detail_mib=memory(proc.pid))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("album", type=Path)
    parser.add_argument("--binary", type=Path, default=TARGET / "lumaview")
    parser.add_argument("--runs", type=int, default=3)
    parser.add_argument("--timeout", type=float, default=5.)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="lumaview-png-") as tmp:
        env = {**os.environ, "XDG_CONFIG_HOME": tmp}
        env.pop("WAYLAND_DISPLAY", None)
        screen = Screen()
        result = [measure(args, screen, env) for _ in range(args.runs)]
        print(json.dumps(dict(sharp_timeout_s=args.timeout, samples=result), indent=2))


if __name__ == "__main__":
    from tool_env import run_local
    run_local(main)
