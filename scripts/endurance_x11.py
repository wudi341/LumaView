#!/usr/bin/env python3
"""Verify numbered JPEGs and process resources on an isolated 24-bit X11 display."""
import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import sys
import tempfile
import time

from Xlib import X
from Xlib.ext import damage

from bench_gallery_native import numbered_digest, numbered_hashes, scene_dimensions, timing_by_resolution
import bench_linux_memory
from bench_x11 import CLOCK, Screen, TARGET, elapsed_ms, memory, opened, summary, ticks, until


def matches(win, geometry, number):
    # The generator encodes all 14 index bits plus dark and light reference cells.
    w, h = scene_dimensions(number)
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


def static_view(screen, proc, window, seconds, snapshot, move_key):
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
    screen.key(window, move_key)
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


def run(args, root, *, memory_map=False, prefetch=True, max_arenas=None,
        step_timing=False, reverse=False, scale=1):
    before = numbered_hashes(args.album)
    files = len(before)
    move_key, direction = ("Left", -1) if reverse else ("Right", 1)
    screen = Screen()
    env = {**os.environ, "XDG_CONFIG_HOME": str(root), "GPUI_X11_SCALE_FACTOR": str(scale)}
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

        def check(index, started=None):
            expected = f"scene{index}.jpg  ({index + 1}/{files})"
            title = None

            def visible():
                nonlocal title
                if not screen.name(window).startswith(expected):
                    return False
                if started is not None and title is None:
                    title = elapsed_ms(started)
                return matches(window, geometry, index)

            until(proc, visible)
            return title

        check(0)
        time.sleep(.8)
        samples = []
        blocks = []
        details = []
        start = time.monotonic()
        cpu = ticks(proc.pid)
        steps = args.steps or files
        for step in range(1, steps + 1):
            index = direction * step % files
            then = CLOCK()
            screen.key(window, move_key)
            issued = elapsed_ms(then) if step_timing else None
            title = check(index, then if step_timing else None)
            pixels = elapsed_ms(then)
            samples.append(pixels)
            if step_timing:
                if title is None or not 0 <= issued <= title <= pixels:
                    raise RuntimeError("Invalid title or marker timing")
                details.append([step, index, issued, title, pixels])
            time.sleep(args.dwell)
            if step % 250 == 0 or step == steps:
                recent = samples[(step - 1) // 250 * 250:]
                state = dict(step=step, **snapshot(), **stats(recent))
                blocks.append(state)
                print(state, file=sys.stderr, flush=True)
        duration = time.monotonic() - start
        used = (ticks(proc.pid) - cpu) / os.sysconf("SC_CLK_TCK")
        idle = static_view(screen, proc, window, args.idle, snapshot, move_key)
        check(direction * (steps + 1) % files)
    if before != numbered_hashes(args.album):
        raise RuntimeError("The source gallery changed during the X11 trial")
    result = dict(sha256=hashlib.sha256(args.binary.read_bytes()).hexdigest(), files=files,
                  verified_jpeg_hashes=len(before), reverse=reverse,
                  ordered_jpeg_digests_sha256=numbered_digest(before),
                  memory_map=memory_map, prefetch=prefetch, max_arenas=max_arenas,
                  window_pixels=[geometry.width, geometry.height], dwell_s=args.dwell,
                  map_ms=mapped, first_ms=first, navigation_s=round(duration, 3), cpu_s=round(used, 3),
                  timing_ms=stats(samples), blocks=blocks, idle=idle,
                  by_resolution=timing_by_resolution(samples, files, reverse=reverse))
    if step_timing:
        result["timing_fields"] = ["step", "index", "key_sent_ms", "title_ms", "pixels_ms"]
        result["step_timing"] = details
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=TARGET / "lumaview")
    parser.add_argument("--album", type=Path, required=True)
    parser.add_argument("--steps", type=int)
    parser.add_argument("--dwell", type=float, default=.025)
    parser.add_argument("--idle", type=float, default=60.)
    parser.add_argument("--step-timing", action="store_true",
                        help="Record each key dispatch, first matching title and matching window pixels")
    parser.add_argument("--reverse", action="store_true",
                        help="Navigate backwards from scene0, including wrap and the final control")
    parser.add_argument("--scale", type=int, choices=(1, 2), default=1)
    parser.add_argument("--memory-map", action="store_true",
                        help="Use fresh caches and sample aggregate Linux counters for the viewer child")
    parser.add_argument("--no-prefetch", action="store_true", help="Disable preloading in the temporary profile")
    parser.add_argument("--max-arenas", type=int,
                        help="Request a glibc arena limit for the viewer child only")
    args = parser.parse_args()
    if args.max_arenas is not None and args.max_arenas < 1:
        parser.error("Expected a positive arena limit")
    if (not math.isfinite(args.dwell) or args.dwell < 0 or not math.isfinite(args.idle)
            or args.idle <= 0 or (args.steps is not None and args.steps < 1)):
        parser.error("Expected positive samples, idle seconds and nonnegative dwell")
    with tempfile.TemporaryDirectory(prefix="lumaview-endurance-") as tmp:
        print(json.dumps(run(args, Path(tmp), memory_map=args.memory_map,
                             prefetch=not args.no_prefetch, max_arenas=args.max_arenas,
                             step_timing=args.step_timing, reverse=args.reverse, scale=args.scale), indent=2))


if __name__ == "__main__":
    from tool_env import run_local
    run_local(main)
