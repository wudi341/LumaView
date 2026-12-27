#!/usr/bin/env python3
"""Measure an actual LumaView release window on a dedicated X11 desktop.

Requires python-xlib and an EWMH window manager. Uses XTEST for keyboard
events and GetImage for pixel observation. Do not run on a shared desktop.
"""
import argparse
import json
import math
import os
from pathlib import Path
import statistics
import subprocess
import tempfile
import time
from contextlib import contextmanager
from Xlib import X, XK, display, error
from Xlib.ext import xtest

ROOT = Path(__file__).resolve().parents[1]
TARGET = ROOT / "target/release"
CLOCK = time.perf_counter_ns


def elapsed_ms(since):
    return round((CLOCK() - since) / 1_000_000, 3)


def summary(values):
    return {"n": len(values), "median": statistics.median(values),
            "p95": sorted(values)[math.ceil(len(values) * .95) - 1],
            "samples": values}


class Screen:
    def __init__(self):
        self.d = display.Display()
        self.root = self.d.screen().root
        if self.d.screen().root_depth != 24 or not self.d.has_extension("XTEST"):
            raise RuntimeError("Use a 24-bit X server with XTEST")
        self.clients = self.d.intern_atom("_NET_CLIENT_LIST")
        self.title = self.d.intern_atom("_NET_WM_NAME")
        if self.windows():
            raise RuntimeError("Use a private display with no other LumaView process")

    def name(self, window):
        # get_full_property first reads 40 bytes and may issue a second
        # request at offset 40. A shorter title between requests (10000
        # wrapping to 1, for example) makes that offset invalid. One X11
        # GetProperty covers our filenames and counter, even with UTF-8.
        title = window.get_property(self.title, X.AnyPropertyType, 0, 1024)
        return title.value.decode("utf-8", errors="replace") if title else ""

    def windows(self):
        # The window list can shrink between requests in a batch close.
        ids = self.root.get_property(self.clients, X.AnyPropertyType, 0, 1024)
        found = []
        for wid in ids.value if ids else []:
            window = self.d.create_resource_object("window", wid)
            try:
                if window.get_attributes().map_state == X.IsViewable and "LumaView" in self.name(window):
                    found.append(window)
            except error.BadWindow:
                continue
        return found

    def key(self, window, name, control=False, shift=False):
        if self.d.get_input_focus().focus != window:
            window.set_input_focus(X.RevertToParent, X.CurrentTime)
            self.d.sync()
        code = self.d.keysym_to_keycode(XK.string_to_keysym(name))
        modifiers = [self.d.keysym_to_keycode(XK.string_to_keysym(key))
                     for key, enabled in (("Control_L", control), ("Shift_L", shift)) if enabled]
        for modifier in modifiers:
            xtest.fake_input(self.d, X.KeyPress, modifier)
        xtest.fake_input(self.d, X.KeyPress, code)
        xtest.fake_input(self.d, X.KeyRelease, code)
        for modifier in reversed(modifiers):
            xtest.fake_input(self.d, X.KeyRelease, modifier)
        self.d.flush()

    @staticmethod
    def sharp(win):
        size = win.get_geometry()
        raw = win.get_image(size.width // 2 + 270, size.height // 2, 64, 1, X.ZPixmap, 0xffffffff)
        if not raw:
            return False
        samples = raw.data[1::4]
        return statistics.mean(abs(a - b) for a, b in zip(samples, samples[1:])) > 130

    def has_photo(self, win, index):
        size = win.get_geometry()
        raw = win.get_image(size.width // 2, size.height // 2, 1, 1, X.ZPixmap, 0xffffffff)
        if not raw:
            return False
        b, g, r = raw.data[:3]
        return (g > 150 and r < 90 and b > 95) if index % 2 else (r > 170 and g < 100 and b < 100)


def until(process, check, timeout=20):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if process.poll() is not None:
            raise RuntimeError(f"LumaView exited with status {process.returncode}")
        result = check()
        if result:
            return result
        time.sleep(.001)
    raise TimeoutError("Expected window or pixels did not appear")


def memory(pid):
    status = Path(f"/proc/{pid}/status").read_text().splitlines()
    fields = {s.split(':')[0]: int(s.split()[1]) for s in status
              if s.startswith(("VmRSS:", "VmHWM:"))}
    return {k: round(v / 1024, 2) for k, v in fields.items()}


def ticks(pid):
    fields = Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()
    return int(fields[11]) + int(fields[12])


@contextmanager
def opened(screen, binary, path, custom_env, ready=None, *, prefix=()):
    begin = CLOCK()
    proc = subprocess.Popen([*prefix, binary, path], env=custom_env)
    try:
        window = until(proc, screen.windows)[0]
        mapped = elapsed_ms(begin)
        until(proc, lambda: ready(window) if ready else screen.has_photo(window, 0))
        visible = elapsed_ms(begin)
        yield proc, window, mapped, visible
        screen.key(window, "w", control=True)
        if proc.wait(timeout=8) != 0:
            raise RuntimeError("Unclean shutdown")
        screen.d.sync()
    finally:
        if proc.poll() is None:
            proc.terminate()
            proc.wait(timeout=5)


def run(args, workspace, screen):
    fixtures = args.fixtures
    if fixtures is None:
        fixtures = workspace / "data"
        scan = json.loads(subprocess.check_output([TARGET / "examples/measure", fixtures]))
    else:
        scan = {}
    variables = {**os.environ, "XDG_CONFIG_HOME": str(workspace / "config"),
                 "XDG_STATE_HOME": str(workspace / "state"),
                 "MESA_SHADER_CACHE_DIR": str(workspace / "mesa")}
    variables.pop("WAYLAND_DISPLAY", None)
    start, first = [], []
    photo = fixtures / "browse/photo0.jpg"
    for _ in range(args.runs):
        with opened(screen, args.binary, photo, variables) as (_, _, mapped, visible):
            start.append(mapped)
            first.append(visible)
    times = []
    with opened(screen, args.binary, photo, variables) as (proc, win, _, _):
        time.sleep(1)
        for index in range(1, 25):
            before = CLOCK()
            screen.key(win, "Right")
            until(proc, lambda: screen.has_photo(win, index))
            times.append(elapsed_ms(before))
            if f"photo{index % 24}.jpg" not in screen.name(win):
                raise RuntimeError("Incorrect file was displayed")
            time.sleep(args.dwell)
        time.sleep(1)
        # Idle reclamation is delayed. Keep both boundaries so the number
        # called idle_mib describes the end of the measured interval.
        before_idle = memory(proc.pid)
        start_ticks = ticks(proc.pid)
        before = CLOCK()
        time.sleep(args.idle)
        used_ticks = ticks(proc.pid) - start_ticks
        idle_s = elapsed_ms(before) / 1000
        idle = memory(proc.pid)
        percent = 100 * used_ticks / os.sysconf("SC_CLK_TCK") / idle_s
    with opened(screen, args.binary, fixtures / "large/large.jpg", variables) as (proc, win, _, large_ms):
        time.sleep(1)
        large_fit = memory(proc.pid)
        before = CLOCK()
        screen.key(win, "1")
        until(proc, lambda: screen.sharp(win))
        sharp_ms = elapsed_ms(before)
        time.sleep(1)
        large_detail = memory(proc.pid)
    return {"map_ms": summary(start), "first_pixels_ms": summary(first),
            "next_pixels_ms": summary(times), "dwell_seconds": args.dwell,
            "before_idle_mib": before_idle, "idle_mib": idle,
            "idle_one_core_pct": round(percent, 3), "idle_seconds": idle_s,
            "large_first_pixels_ms": large_ms, "large_1to1_sharp_ms": sharp_ms, "large_fit_mib": large_fit,
            "large_detail_mib": large_detail, **scan}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=TARGET / "lumaview")
    parser.add_argument("--fixtures", type=Path, help="Reuse a directory from the measure example")
    parser.add_argument("--runs", type=int, default=7)
    parser.add_argument("--idle", type=float, default=5)
    parser.add_argument("--dwell", type=float, default=.2)
    args = parser.parse_args()
    if args.runs < 1 or not math.isfinite(args.idle) or args.idle <= 0:
        parser.error("Runs and idle interval must be positive")
    if not math.isfinite(args.dwell) or args.dwell < 0:
        parser.error("Dwell time must be finite and nonnegative")
    with tempfile.TemporaryDirectory(prefix="lumaview-bench-") as tmp:
        print(json.dumps(run(args, Path(tmp), Screen()), indent=2))


if __name__ == "__main__":
    from tool_env import run_local
    run_local(main)
