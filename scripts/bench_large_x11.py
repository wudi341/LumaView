#!/usr/bin/env python3
"""Measure large-photo navigation in an isolated X11 display with XTEST."""
import argparse
import json
import os
from pathlib import Path
import tempfile
import time

from bench_x11 import CLOCK, Screen, TARGET, elapsed_ms, memory, opened, summary, ticks, until


def damage_counter(screen, window):
    """Count client-area damage notifications, not physical GPU frames."""
    from Xlib.ext import damage
    screen.d.damage_query_version()
    code = screen.d.query_extension("DAMAGE").first_event + damage.DamageNotifyCode
    token = window.damage_create(damage.DamageReportRawRectangles)

    def collect():
        number = 0
        screen.d.sync()
        while screen.d.pending_events():
            event = screen.d.next_event()
            if event.type == code and event.damage == token:
                number += 1
        return number

    return collect


def run(args, root):
    album = args.fixtures / "browse"
    photos = list(album.glob("photo*.jpg"))
    count = len(photos)
    if count < 4 or count % 2 or not all((album / f"photo{i}.jpg").is_file() for i in range(count)):
        raise ValueError("Use the even-sized browse album from the release measure example")
    config = root / "LumaView"
    config.mkdir()
    (config / "settings.toml").write_text(f"prefetch={str(not args.no_prefetch).lower()}\n"
                                          f"cache_mib={args.cache_mib}\n",
                                          encoding="utf-8")
    env = {**os.environ, "XDG_CONFIG_HOME": str(root)}
    env.pop("WAYLAND_DISPLAY", None)
    screen = Screen()
    with opened(screen, args.binary, album / "photo0.jpg", env) as (proc, win, mapped, first):
        def visible(index):
            return (screen.name(win).startswith(f"photo{index}.jpg ")
                    and screen.has_photo(win, index))

        until(proc, lambda: f"1/{count})" in screen.name(win))
        count_changes = damage_counter(screen, win) if args.damage else None
        time.sleep(.8)
        changes = []
        if count_changes:
            count_changes()
        initial = memory(proc.pid)
        cpu = ticks(proc.pid)
        durations, samples = [], []
        index = 0
        for _ in range(args.steps or count):
            start = CLOCK()
            screen.key(win, "Right")
            index = (index + 1) % count
            until(proc, lambda: visible(index))
            durations.append(elapsed_ms(start))
            time.sleep(args.dwell)
            if count_changes:
                changes.append(count_changes())
            if len(durations) % 12 == 0:
                samples.append(dict(step=len(durations), **memory(proc.pid)))
        after = memory(proc.pid)
        seconds = (ticks(proc.pid) - cpu) / os.sysconf("SC_CLK_TCK")
        pause = None
        if args.rest:
            time.sleep(1)
            before = memory(proc.pid)
            time.sleep(args.rest)
            settled = memory(proc.pid)
            if not visible(index):
                raise RuntimeError("Idle window lost its current image")
            start = CLOCK()
            screen.key(win, "Right")
            index = (index + 1) % count
            until(proc, lambda: visible(index))
            pause = dict(seconds=args.rest, before_mib=before, after_mib=settled,
                         resume_ms=elapsed_ms(start))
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
        return dict(files=count, window_pixels=[size.width, size.height], cache_mib=args.cache_mib,
                    damage_events=changes if count_changes else None,
                    dwell_s=args.dwell, prefetch=not args.no_prefetch,
                    mapped_ms=mapped, first_ms=first, initial_mib=initial,
                    next_ms=summary(durations), navigation_cpu_s=seconds,
                    samples_mib=samples, after_navigation_mib=after, pause=pause,
                    after_reverse_burst_mib=memory(proc.pid),
                    final_file=f"photo{index}.jpg")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=TARGET / "lumaview")
    parser.add_argument("--fixtures", type=Path, required=True)
    parser.add_argument("--dwell", type=float, default=.45)
    parser.add_argument("--steps", type=int)
    parser.add_argument("--rest", type=float, default=0,
                        help="Measure settled RSS and time to the next photo after pausing")
    parser.add_argument("--no-prefetch", action="store_true")
    parser.add_argument("--damage", action="store_true", help="Observe XDamage between inputs")
    parser.add_argument("--cache-mib", type=int, default=64)
    args = parser.parse_args()
    if not 32 <= args.cache_mib <= 1024:
        parser.error("Use a cache between 32 and 1024 MiB")
    if args.dwell < 0 or args.rest < 0 or (args.steps is not None and args.steps < 1):
        parser.error("Use a positive number of steps and a nonnegative dwell interval")
    with tempfile.TemporaryDirectory(prefix="lumaview-large-") as tmp:
        print(json.dumps(run(args, Path(tmp)), indent=2))


if __name__ == "__main__":
    from tool_env import run_local
    run_local(main)
