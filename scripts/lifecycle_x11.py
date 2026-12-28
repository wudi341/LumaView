#!/usr/bin/env python3
"""Repeatedly open and close real image windows on a dedicated X11 display."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time

from bench_x11 import CLOCK, Screen, TARGET, elapsed_ms, opened, ticks, until
from endurance_x11 import resources, stats
from Xlib import X
from Xlib.ext import damage


def redraws(binary, album, steps, root):
    """Observe actual drawing on two side-by-side windows of one process."""
    if len(list(album.glob("photo*.jpg"))) != 24:
        raise ValueError("Use the standard 24-image measure album")
    screen = Screen()
    if screen.root.get_geometry().width < 1420:
        raise ValueError("Need a dedicated desktop at least 1420 pixels wide")
    env = {**os.environ, "XDG_CONFIG_HOME": str(root / "prefs"), "GPUI_X11_SCALE_FACTOR": "1"}
    env.pop("WAYLAND_DISPLAY", None)
    proc = subprocess.Popen([binary, album / "photo0.jpg", album / "photo8.jpg"], env=env)
    try:
        def named(name):
            return next((w for w in screen.windows() if screen.name(w).startswith(name + " ")), None)

        active = until(proc, lambda: named("photo0.jpg"))
        idle = until(proc, lambda: named("photo8.jpg"))
        for i, win in enumerate([active, idle]):
            win.configure(x=10 + 700 * i, y=50, width=680, height=520)
        screen.d.sync()
        until(proc, lambda: all(w.get_geometry().width == 680 for w in (active, idle))
              and screen.has_photo(active, 0) and screen.has_photo(idle, 8))
        time.sleep(.7)
        screen.d.damage_query_version()
        code = screen.d.query_extension("DAMAGE").first_event + damage.DamageNotifyCode
        tokens = [w.damage_create(damage.DamageReportRawRectangles) for w in [active, idle]]

        def counts():
            total = [0, 0]
            screen.d.sync()
            while screen.d.pending_events():
                event = screen.d.next_event()
                if event.type == code and event.damage in tokens:
                    total[tokens.index(event.damage)] += 1
            return total

        screen.key(idle, "i")
        time.sleep(.5)
        counts()
        screen.key(idle, "i")
        time.sleep(.5)
        positive = counts()[1]
        screen.key(active, "0")
        time.sleep(1)
        counts()
        start = ticks(proc.pid)
        for i in range(1, steps + 1):
            index = i % 24
            screen.key(active, "Right")
            until(proc, lambda: screen.name(active).startswith(f"photo{index}.jpg ")
                  and screen.has_photo(active, index))
            time.sleep(.08)
        time.sleep(.5)
        changed, stationary = counts()
        seconds = (ticks(proc.pid) - start) / os.sysconf("SC_CLK_TCK")
        if not (positive and changed and screen.name(idle).startswith("photo8.jpg ") and screen.has_photo(idle, 8)):
            raise AssertionError("Missing input, window, image, or XDamage control")
        result = dict(steps=steps, positive_control=positive, active=changed, other=stationary,
                      cpu_s=seconds, memory=resources(proc.pid))
        screen.key(active, "w", control=True)
        until(proc, lambda: screen.windows() == [idle])
        screen.key(idle, "w", control=True)
        if proc.wait(timeout=10) != 0:
            raise AssertionError("Unclean exit")
        return result
    finally:
        if proc.poll() is None:
            proc.terminate()
            proc.wait(timeout=10)


def wait_for_activation(screen, proc, window):
    """Wait for both Openbox and the X server to route keys to this client."""
    active = screen.d.intern_atom("_NET_ACTIVE_WINDOW")

    def ready():
        value = screen.root.get_full_property(active, X.AnyPropertyType)
        return (value is not None and len(value.value) == 1 and value.value[0] == window.id
                and screen.d.get_input_focus().focus == window)

    try:
        until(proc, ready)
    except TimeoutError as exc:
        raise TimeoutError("Window manager activation and X11 keyboard focus did not agree") from exc


def run(binary, source, cycles, root):
    photo = root / "图 01 #.jpg"
    shutil.copyfile(source, photo)
    digest = hashlib.sha256(photo.read_bytes()).hexdigest()
    screen = Screen()
    env = {**os.environ, "XDG_CONFIG_HOME": str(root / "prefs")}
    env.pop("WAYLAND_DISPLAY", None)
    snapshots, closes, focus_waits = [], [], []
    with opened(screen, binary, photo, env) as (proc, primary, _, _):
        time.sleep(.5)
        wait_for_activation(screen, proc, primary)
        initial = resources(proc.pid)
        for step in range(1, cycles + 1):
            screen.key(primary, "n", control=True)
            other = until(proc, lambda: next((w for w in screen.windows() if w != primary), None))
            wait_for_activation(screen, proc, other)
            screen.key(other, "r", control=True, shift=True)
            for key in ["Home", "Down", "Return"]:
                screen.key(other, key)
            until(proc, lambda: photo.name in screen.name(other) and screen.has_photo(other, 0))
            if step % 3 == 1:
                screen.key(other, "1")
                until(proc, lambda: screen.sharp(other))
            elif step % 3 == 2:
                screen.key(other, "Up")
                time.sleep(.1)
            else:
                # Wait for the empty frame during reload before sending
                # Close. The decoder may finish before the input arrives.
                screen.key(other, "F5")
                until(proc, lambda: not screen.has_photo(other, 0))
            start = CLOCK()
            screen.key(other, "w", control=True)
            until(proc, lambda: screen.windows() == [primary] and screen.has_photo(primary, 0))
            closes.append(elapsed_ms(start))
            # An unmapped child can disappear from _NET_CLIENT_LIST before
            # keyboard focus returns. Keep this separate from close latency.
            start = CLOCK()
            wait_for_activation(screen, proc, primary)
            focus_waits.append(elapsed_ms(start))
            if step % 10 == 0 or step == cycles:
                time.sleep(.3)
                state = dict(step=step, **resources(proc.pid))
                print(state, file=sys.stderr, flush=True)
                snapshots.append(state)
        time.sleep(2)
        after = resources(proc.pid)
        screen.key(primary, "1")
        until(proc, lambda: screen.sharp(primary))
        screen.key(primary, "0")
        until(proc, lambda: not screen.sharp(primary) and screen.has_photo(primary, 0))
    if hashlib.sha256(photo.read_bytes()).hexdigest() != digest:
        raise AssertionError("The test copy was modified")
    return dict(binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(), source_sha256=digest,
                initial=initial, samples=snapshots, settled=after, close_ms=stats(closes),
                focus_wait_ms=stats(focus_waits))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=TARGET / "lumaview")
    parser.add_argument("--fixtures", type=Path, required=True, help="Album generated by measure")
    parser.add_argument("--cycles", type=int, default=90)
    parser.add_argument("--redraws", type=int, help="Measure inactive window damage for N switches")
    args = parser.parse_args()
    if args.cycles < 1 or (args.redraws is not None and args.redraws < 1):
        parser.error("Choose a positive number of cycles")
    with tempfile.TemporaryDirectory(prefix="lumaview-lifetime-") as tmp:
        if args.redraws:
            result = redraws(args.binary, args.fixtures / "browse", args.redraws, Path(tmp))
        else:
            result = run(args.binary, args.fixtures / "large/large.jpg", args.cycles, Path(tmp))
        print(json.dumps(result, indent=2))


if __name__ == "__main__":
    from tool_env import run_local
    run_local(main)
