#!/usr/bin/env python3
"""Verify numbered JPEGs and process resources on an isolated 24-bit X11 display."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import sys
import tempfile
import time

from Xlib import X
from Xlib.ext import damage

from bench_gallery_native import numbered_hashes
import bench_linux_memory
from bench_x11 import CLOCK, Screen, TARGET, elapsed_ms, memory, opened, summary, ticks, until


def dimensions(n):
    if n % 1000 == 0:
        return 8192, 5462
    if n % 250 == 0:
        return 3840, 2160
    if n % 25 == 0:
        return 1920, 1080
    return 640, 400


def matches(win, geometry, number):
    # The generator encodes all 14 index bits plus dark and light reference cells.
    w, h = dimensions(number)
    width, height = geometry.width, geometry.height
    scale = min(width / w, height / h, 1.)
    row = win.get_image(0, round(height / 2 + h * scale / 4), width, 1, X.ZPixmap, 0xffffffff)
    if not row:
        return False
    for bit in range(16):
        x = round(width / 2 + (9.5 + bit * 3 - 32) * w * scale / 64)
        luminance = row.data[x * 4 + 1]
        light = (number | 0x8000) & (1 << bit)
        if (light and luminance < 180) or (not light and luminance > 70):
            return False
    return True


def resources(pid):
    proc = Path(f"/proc/{pid}")
    return dict(**memory(pid), descriptors=len(list((proc / "fd").iterdir())),
                threads=len(list((proc / "task").iterdir())))


def static_view(screen, proc, window, seconds, snapshot):
    """Measure actual XDamage with a positive control on both sides."""
    screen.d.damage_query_version()
    code = screen.d.query_extension("DAMAGE").first_event + damage.DamageNotifyCode
    token = window.damage_create(damage.DamageReportRawRectangles)

    def observe(duration):
        count = 0
        stop = time.monotonic() + duration
        while True:
            screen.d.sync()
            while screen.d.pending_events():
                event = screen.d.next_event()
                if event.type == code and event.damage == token:
                    count += 1
            if time.monotonic() >= stop:
                return count
            time.sleep(.1)

    observe(.5)
    screen.key(window, "i")
    panel = observe(.8)
    screen.key(window, "i")
    observe(3)
    before = snapshot()
    cpu = ticks(proc.pid)
    start = time.monotonic()
    events = observe(seconds)
    duration = time.monotonic() - start
    cpu_s = (ticks(proc.pid) - cpu) / os.sysconf("SC_CLK_TCK")
    after = snapshot()
    screen.key(window, "Right")
    active = observe(1)
    screen.d.damage_destroy(token)
    if not (panel and active):
        raise RuntimeError("Missing XDamage positive control")
    return dict(seconds=round(duration, 3), one_core_pct=round(100 * cpu_s / duration, 3),
                before=before, after=after, panel_events=panel, idle_events=events, next_events=active)


def stats(samples):
    data = summary(samples)
    del data["samples"]
    return dict(**data, maximum=max(samples))


def run(args, root, *, memory_map=False, prefetch=True, max_arenas=None):
    before = numbered_hashes(args.album)
    files = len(before)
    screen = Screen()
    env = {**os.environ, "XDG_CONFIG_HOME": str(root), "GPUI_X11_SCALE_FACTOR": "1"}
    env.pop("WAYLAND_DISPLAY", None)
    if not prefetch:
        config = root / "LumaView"
        config.mkdir()
        (config / "settings.toml").write_text("prefetch=false\n", encoding="utf-8")
    if max_arenas is not None:
        env["MALLOC_ARENA_MAX"] = str(max_arenas)
    if memory_map:
        env["XDG_CACHE_HOME"] = str(root / "cache")
        env["XDG_STATE_HOME"] = str(root / "state")
    with opened(screen, args.binary, args.album, env) as (proc, window, mapped, first):
        geometry = window.get_geometry()

        def snapshot():
            data = resources(proc.pid)
            if memory_map:
                data.update(bench_linux_memory.sample(proc.pid))
            return data

        def check(index):
            expected = f"scene{index}.jpg  ({index + 1}/{files})"
            until(proc, lambda: screen.name(window).startswith(expected) and matches(window, geometry, index))

        check(0)
        time.sleep(.8)
        samples = []
        blocks = []
        start = time.monotonic()
        cpu = ticks(proc.pid)
        steps = args.steps or files
        for step in range(1, steps + 1):
            then = CLOCK()
            screen.key(window, "Right")
            check(step % files)
            samples.append(elapsed_ms(then))
            time.sleep(args.dwell)
            if step % 250 == 0 or step == steps:
                recent = samples[(step - 1) // 250 * 250:]
                state = dict(step=step, **snapshot(), **stats(recent))
                blocks.append(state)
                print(state, file=sys.stderr, flush=True)
        duration = time.monotonic() - start
        used = (ticks(proc.pid) - cpu) / os.sysconf("SC_CLK_TCK")
        idle = static_view(screen, proc, window, args.idle, snapshot)
        check((steps + 1) % files)
    if before != numbered_hashes(args.album):
        raise RuntimeError("The source gallery changed during the X11 trial")
    return dict(sha256=hashlib.sha256(args.binary.read_bytes()).hexdigest(), files=files,
                verified_jpeg_hashes=len(before),
                memory_map=memory_map, prefetch=prefetch, max_arenas=max_arenas,
                window_pixels=[geometry.width, geometry.height], dwell_s=args.dwell,
                map_ms=mapped, first_ms=first, navigation_s=round(duration, 3), cpu_s=round(used, 3),
                timing_ms=stats(samples), blocks=blocks, idle=idle)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=TARGET / "lumaview")
    parser.add_argument("--album", type=Path, required=True)
    parser.add_argument("--steps", type=int)
    parser.add_argument("--dwell", type=float, default=.025)
    parser.add_argument("--idle", type=float, default=60.)
    parser.add_argument("--memory-map", action="store_true",
                        help="Use fresh caches and sample aggregate Linux counters for the viewer child")
    parser.add_argument("--no-prefetch", action="store_true", help="Disable preloading in the temporary profile")
    parser.add_argument("--max-arenas", type=int,
                        help="Request a glibc arena limit for the viewer child only")
    args = parser.parse_args()
    if args.max_arenas is not None and args.max_arenas < 1:
        parser.error("Expected a positive arena limit")
    if args.dwell < 0 or args.idle <= 0 or (args.steps is not None and args.steps < 1):
        parser.error("Expected positive samples, idle seconds and nonnegative dwell")
    with tempfile.TemporaryDirectory(prefix="lumaview-endurance-") as tmp:
        print(json.dumps(run(args, Path(tmp), memory_map=args.memory_map,
                             prefetch=not args.no_prefetch, max_arenas=args.max_arenas), indent=2))


if __name__ == "__main__":
    from tool_env import run_local
    run_local(main)
