#!/usr/bin/env python3
"""Time short groups of arrow keys on a disposable 24-bit X11 desktop.

Use a fresh directory produced by measure --large. Each group must end
with the same pixels as the same photo loaded directly in a new process.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import tempfile
import time

from Xlib import X

from bench_x11 import CLOCK, TARGET, Screen, elapsed_ms, memory, opened, summary, ticks, until


def patch(win):
    size = win.get_geometry()
    row = win.get_image(size.width // 5, size.height // 4, 192, 96, X.ZPixmap, 0xffffffff)
    if not row:
        raise RuntimeError("Missing image patch")
    return row.data


def run(args, root):
    album = args.fixtures / "browse"
    count = len(list(album.glob("photo*.jpg")))
    if (count % 2 or count <= args.groups * args.keys or
            not all((album / f"photo{i}.jpg").is_file() for i in range(count))):
        raise ValueError("Prepare more than groups × keys photos with measure --large")
    screen = Screen()
    config = root / "LumaView/settings.toml"
    config.parent.mkdir()
    config.write_text("prefetch=false\nhistory=false\nrestore_window=false\n")
    env = {**os.environ, "XDG_CONFIG_HOME": str(root)}
    env.pop("WAYLAND_DISPLAY", None)
    direction = -1 if args.reverse else 1

    def index(step):
        return (step * direction) % count

    reference = {}
    for group in range(1, args.groups + 1):
        n = index(group * args.keys)
        path = album / f"photo{n}.jpg"
        with opened(screen, args.binary, path, env, ready=lambda w: screen.has_photo(w, n)) as (_, win, _, _):
            reference[n] = patch(win)
    config.write_text("prefetch=true\nhistory=false\nrestore_window=false\n")
    with opened(screen, args.binary, album / "photo0.jpg", env) as (proc, win, _, _):
        until(proc, lambda: f"(1/{count})" in screen.name(win))
        size = win.get_geometry()
        time.sleep(args.gap)
        cpu = ticks(proc.pid)
        rows = []
        gaps = []

        def visible(n):
            return (screen.name(win).startswith(f"photo{n}.jpg  ({n+1}/{count})")
                    and screen.has_photo(win, n))

        for group in range(args.groups):
            samples = []
            for key in range(args.keys):
                n = index(group * args.keys + key + 1)
                start = CLOCK()
                screen.key(win, "Left" if args.reverse else "Right")
                until(proc, lambda: visible(n))
                samples.append(elapsed_ms(start))
                if key + 1 < args.keys:
                    time.sleep(args.dwell)
            rows.append(samples)
            stop = CLOCK()
            while patch(win) != reference[n]:
                if elapsed_ms(stop) >= args.gap * 1000:
                    raise AssertionError(f"Photo {n} has not reached its direct-open fit")
                time.sleep(.01)
            gaps.append(elapsed_ms(stop))
            time.sleep(max(0., args.gap - elapsed_ms(stop) / 1000))
            if not visible(n) or patch(win) != reference[n]:
                raise AssertionError(f"Unstable selection after group {group + 1}")
        cpu_s = (ticks(proc.pid) - cpu) / os.sysconf("SC_CLK_TCK")
        return dict(sha256=hashlib.sha256(args.binary.read_bytes()).hexdigest(),
                    viewport=[size.width, size.height], files=count, groups=args.groups,
                    keys=args.keys, dwell_s=args.dwell, gap_s=args.gap, reverse=args.reverse,
                    by_position_ms=[summary(list(col)) for col in zip(*rows)],
                    overall_ms=summary([t for row in rows for t in row]),
                    settle_after_last_ms=summary(gaps), cpu_s=cpu_s, memory=memory(proc.pid))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=TARGET / "lumaview")
    parser.add_argument("--fixtures", type=Path, required=True)
    parser.add_argument("--groups", type=int, default=8)
    parser.add_argument("--keys", type=int, default=6)
    parser.add_argument("--dwell", type=float, default=.1)
    parser.add_argument("--gap", type=float, default=1.5)
    parser.add_argument("--reverse", action="store_true")
    args = parser.parse_args()
    if args.groups < 1 or args.keys < 1 or args.dwell < 0 or args.gap <= 0:
        parser.error("Expected positive groups, keys, gap and nonnegative dwell")
    with tempfile.TemporaryDirectory(prefix="lumaview-bursts-") as tmp:
        print(json.dumps(run(args, Path(tmp)), indent=2))


if __name__ == "__main__":
    from tool_env import run_local
    run_local(main)
