#!/usr/bin/env python3
"""Check 1:1 TIFF crops after real pointer drags on a disposable X11 display."""
import argparse
import json
import math
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

from PIL import Image
from Xlib import X
from Xlib.ext import xtest

ROOT = Path.cwd()
sys.path.insert(0, str(ROOT / "scripts"))
from bench_pair_x11 import digest
from bench_x11 import Screen, opened, until
from check_build import check_report
from tool_env import run_local

W, H = 4096, 2264
STAGES = ("EXIF 6", "clockwise", "mirror", "flip")


def require(ok, note):
    if not ok:
        raise ValueError(note)


def ramp(n, size):
    return 20 + 215 * n // (size - 1)


def chart(work):
    source = work / "axes.ppm"
    axes = work / "axes.tiff"
    # Red encodes sensor x, blue encodes sensor y. Each adjacent horizontal
    # or vertical pair must change green by exactly 205 at actual size.
    row = bytearray(W * 3)
    row[::3] = bytes(ramp(x, W) for x in range(W))
    with source.open("xb") as out:
        out.write(f"P6\n{W} {H}\n255\n".encode())
        for y in range(H):
            row[1::3] = (bytes([230, 25]) if y % 2 else bytes([25, 230])) * (W // 2)
            row[2::3] = bytes([ramp(y, H)]) * W
            out.write(row)
    subprocess.run(["magick", source, "-strip", "-type", "TrueColor", "-depth", "16",
                    "-orient", "RightTop", "-define", "tiff:endian=msb", "-define",
                    "tiff:tile-geometry=144x128", "-compress", "LZW", axes],
                   check=True, timeout=90)
    with Image.open(axes) as photo:
        tags = photo.tag_v2
        require([tags[n] for n in (256, 257, 258, 259, 274, 317, 322, 323)]
                == [W, H, (16, 16, 16), 5, 6, 2, 144, 128], "Incorrect TIFF layout")
        photo.load()
        require(photo.size == (H, W), "Reference did not honor EXIF")
        for x, y in [(0, 0), (H - 1, W - 1), (123, 4001), (145, 555)]:
            require(photo.getpixel((x, y)) == color(0, x, y), "Reference pixel mismatch")
    return axes


def color(stage, x, y):
    # Each command operates on what was displayed after the previous one.
    x, y = [(y, H - 1 - x), (W - 1 - x, H - 1 - y), (x, H - 1 - y), (x, y)][stage]
    return ramp(x, W), 25 if (x + y) % 2 == 0 else 230, ramp(y, H)


def fit(win, stage):
    size = win.get_geometry()
    w, h = (H, W) if stage == 0 else (W, H)
    scale = min(size.width / w, size.height / h)
    for dx, dy in ((-84, -62), (80, -80), (70, 76)):
        px = win.get_image(size.width // 2 + dx, size.height // 2 + dy, 1, 1, X.ZPixmap, 0xffffffff)
        rgb = px.data[2::-1]
        expected = color(stage, int(w / 2 + dx / scale), int(h / 2 + dy / scale))
        if any(abs(rgb[i] - expected[i]) > 2 for i in (0, 2)):
            return False
    return True


def patch(proc, win, stage, center):
    size = win.get_geometry()
    cx, cy = center
    expected = [color(stage, x, y) for y in range(cy - 8, cy + 8) for x in range(cx - 16, cx + 16)]
    result = dict(center=center)

    def ready():
        view = win.get_image(size.width // 2 - 16, size.height // 2 - 8, 32, 16, X.ZPixmap, 0xffffffff)
        require(len(view.data) == 32 * 16 * 4, "Incomplete readback")
        result["max_error"] = max(abs(view.data[4 * i + 2 - k] - value)
                                  for i, p in enumerate(expected) for k, value in enumerate(p))
        return result["max_error"] <= 1

    try:
        until(proc, ready, timeout=8)
    except TimeoutError as exc:
        raise TimeoutError(f"{STAGES[stage]} region did not settle {result}") from exc
    return result


def drag(screen, win, start, target, scale):
    # Pointer events are in physical screen coordinates. Keep both endpoints
    # inside the client area and away from the toolbar.
    size = win.get_geometry()
    dx, dy = [a - b for a, b in zip(start, target)]
    steps = max(1, math.ceil(abs(dx) / (640 * scale)), math.ceil(abs(dy) / (360 * scale)))

    def move(x, y):
        point = screen.root.translate_coords(win, x, y)
        xtest.fake_input(screen.d, X.MotionNotify, x=point.x, y=point.y)
        screen.d.sync()
        time.sleep(.055)

    for i in range(steps):
        require(screen.d.get_input_focus().focus == win, "The test window lost focus")
        vx = round((i + 1) * dx / steps) - round(i * dx / steps)
        vy = round((i + 1) * dy / steps) - round(i * dy / steps)
        x = size.width // 2 - vx // 2 + (20 if i % 2 else -20)
        y = size.height // 2 - vy // 2
        move(x, y)
        xtest.fake_input(screen.d, X.ButtonPress, 1)
        screen.d.sync()
        try:
            move(x + vx // 2, y + vy // 2)
            move(x + vx, y + vy)
        finally:
            xtest.fake_input(screen.d, X.ButtonRelease, 1)
            screen.d.sync()
        time.sleep(.07)
    return steps


def visit(screen, viewer, path, root, scale):
    env = {**os.environ, "GPUI_X11_SCALE_FACTOR": str(scale),
           "XDG_CONFIG_HOME": str(root / "config"), "XDG_STATE_HOME": str(root / "state")}
    env.pop("WAYLAND_DISPLAY", None)
    result = []
    with opened(screen, viewer, path, env, ready=lambda win: fit(win, 0)) as (proc, win, _, _):
        size = win.get_geometry()
        require((size.width, size.height) == (980 * scale, 680 * scale), "Unexpected viewport")
        for i, label in enumerate(STAGES):
            print(f"{scale}x {label}", file=sys.stderr, flush=True)
            if i:
                screen.key(win, "Up" if i == 1 else "f", control=i == 3)
                until(proc, lambda: fit(win, i))
            screen.key(win, "1")
            w, h = (H, W) if i == 0 else (W, H)
            previous = (w // 2, h // 2)
            rows = [patch(proc, win, i, previous)]
            for center in ((w - 20, h - 20), (20, 20)):
                count = drag(screen, win, previous, center, scale)
                rows.append(dict(drags=count, **patch(proc, win, i, center)))
                previous = center
            result.append(dict(stage=label, regions=rows))
            screen.key(win, "0")
            until(proc, lambda: fit(win, i))
    return dict(scale=scale, viewport=[size.width, size.height], observations=result)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--viewer", required=True, type=Path)
    parser.add_argument("--sha256", required=True)
    args = parser.parse_args()
    viewer = args.viewer.resolve(strict=True)
    require(digest(viewer) == args.sha256, "Unexpected program")
    check_report(subprocess.check_output([viewer, "--build-info"], text=True, timeout=15), "Linux")
    screen = Screen()
    display = screen.root.get_geometry()
    require(not screen.windows() and display.width >= 2100 and display.height >= 1500,
            "Use a fresh dedicated X11 desktop")
    with tempfile.TemporaryDirectory(prefix="lumaview-regions-") as tmp:
        work = Path(tmp)
        photo = chart(work)
        result = dict(sha256=args.sha256, tiff_sha256=digest(photo), runs=[])
        for scale in (1, 1.5, 2):
            result["runs"].append(visit(screen, viewer, photo, work / str(scale), scale))
            require(digest(photo) == result["tiff_sha256"], "Source changed")
        require(digest(viewer) == args.sha256, "Program changed")
        print(json.dumps(result, indent=2, allow_nan=False))


if __name__ == "__main__":
    run_local(main)
