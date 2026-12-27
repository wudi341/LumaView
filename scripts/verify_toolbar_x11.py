#!/usr/bin/env python3
"""Click the real GPUI toolbar in a dedicated XTEST desktop, 980x680 client at 1x."""
import argparse
import os
from pathlib import Path
import tempfile
import time
import tomllib

from Xlib import X
from Xlib.ext import xtest

from bench_x11 import ROOT, TARGET, Screen, opened, until
from verify_x11 import animation_channel, marker, settings_window


class Pointer:
    def __init__(self, screen, window, expected=(980, 680)):
        self.screen, self.window = screen, window
        size = window.get_geometry()
        if (size.width, size.height) != expected:
            raise RuntimeError(f"Unexpected window geometry. Expected {expected}.")

    def move(self, x, y):
        pos = self.screen.root.translate_coords(self.window, x, y)
        xtest.fake_input(self.screen.d, X.MotionNotify, x=pos.x, y=pos.y)
        self.screen.d.sync()
        time.sleep(.09)

    def click(self, x, y=640):
        self.move(x, y)
        xtest.fake_input(self.screen.d, X.ButtonPress, 1)
        xtest.fake_input(self.screen.d, X.ButtonRelease, 1)
        self.screen.d.sync()
        time.sleep(.17)

    def background(self, x, y):
        pixel = self.window.get_image(x, y, 1, 1, X.ZPixmap, 0xffffffff).data[:3]
        return max(pixel) - min(pixel) < 9 and max(pixel) < 35


def still(screen, binary, env, source, settings):
    with opened(screen, binary, source, env) as (proc, win, _, _):
        until(proc, lambda: "(1/24)" in screen.name(win))
        mouse = Pointer(screen, win)
        bg = mouse.background
        mouse.move(190, 500)
        until(proc, lambda: not bg(251, 640))
        mouse.click(286)
        until(proc, lambda: "(2/24)" in screen.name(win) and screen.has_photo(win, 1))
        mouse.click(251)
        until(proc, lambda: "(1/24)" in screen.name(win) and screen.has_photo(win, 0))
        # Compare image edges with the dark letterbox, independently of
        # the zoom percentage shown in the button.
        until(proc, lambda: bg(300, 40))
        mouse.click(422)
        until(proc, lambda: not bg(300, 40))
        mouse.click(331)
        until(proc, lambda: bg(300, 40))
        mouse.click(378)
        until(proc, lambda: not bg(300, 5))
        mouse.click(456)
        until(proc, lambda: bg(300, 40))
        mouse.click(500)
        until(proc, lambda: not bg(130, 640))
        mouse.click(130, 642)  # second thumbnail
        until(proc, lambda: "(2/24)" in screen.name(win) and screen.has_photo(win, 1))
        mouse.click(500, 562)  # toolbar shifted up by the filmstrip
        mouse.click(535)
        until(proc, lambda: marker(win, .25, False) and marker(win, .75, True))
        mouse.click(535)
        until(proc, lambda: screen.has_photo(win, 2))
        mouse.click(580)
        until(proc, lambda: bg(60, 280) and not bg(410, 35))
        for value in ("true", "false"):
            mouse.click(616)
            until(proc, lambda: f"checker = {value}" in settings.read_text(encoding="utf-8"))
        mouse.click(659)
        until(proc, lambda: not bg(809, 98))
        mouse.click(932, 45)
        until(proc, lambda: bg(809, 98))
        mouse.click(693)
        until(proc, lambda: win.get_geometry().width == screen.root.get_geometry().width)
        screen.key(win, "Escape")
        until(proc, lambda: win.get_geometry().width == 980)
        mouse.move(220, 457)
        until(proc, lambda: not bg(251, 640))
        mouse.click(728)
        # Right edge of the menu, outside the rotated image.
        until(proc, lambda: not bg(686, 520))
        screen.key(win, "Escape")
        until(proc, lambda: bg(686, 520))
        mouse.move(208, 500)
        until(proc, lambda: not bg(251, 640))
        until(proc, lambda: bg(251, 640))
        print("Verified toolbar navigation, zoom, strip, compare, rotation, grid, info, fullscreen, menu and hiding.")


def animated(screen, binary, env):
    path = ROOT / "tests/fixtures/animated/rgb.gif"
    with opened(screen, binary, path, env, ready=lambda w: animation_channel(w) is not None) as (proc, win, _, _):
        until(proc, lambda: "(2/3)" in screen.name(win))
        mouse = Pointer(screen, win)
        mouse.move(262, 466)
        until(proc, lambda: not mouse.background(292, 640))
        mouse.click(292)
        paused = animation_channel(win)
        for _ in range(8):
            time.sleep(.075)
            if paused is None or animation_channel(win) != paused:
                raise AssertionError("Pause did not hold the frame")
        mouse.click(326)
        until(proc, lambda: animation_channel(win) == (paused + 1) % 3)
        time.sleep(.35)
        if animation_channel(win) != (paused + 1) % 3:
            raise AssertionError("Step did not leave playback paused")
        mouse.click(292)
        for channel in range(3):
            until(proc, lambda: animation_channel(win) == channel)
        print("Verified toolbar pause, forward step and resumed playback.")


def history_controls(screen, binary, env, album, settings):
    """Click settings, check persisted state and reopen in an independent process."""
    settings.write_text('language="english"\nhistory=true\nrestore_window=false\n', encoding="utf-8")
    first = album / "photo0.jpg"
    second = album / "photo1.jpg"

    def state(enabled, paths):
        data = tomllib.loads(settings.read_text(encoding="utf-8"))
        return (data.get("history") is enabled
                and data.get("recent") == [str(p.resolve()) for p in paths])

    def click(proc, win, x, y):
        screen.key(win, "comma", control=True)
        panel = until(proc, lambda: settings_window(screen))
        time.sleep(.35)
        Pointer(screen, panel, (540, 650)).click(x, y)
        screen.key(panel, "Escape")
        until(proc, lambda: settings_window(screen) is None)

    with opened(screen, binary, first, env) as (proc, win, _, _):
        until(proc, lambda: state(True, [first]))
        click(proc, win, 102, 608)  # Clear recent images.
        until(proc, lambda: state(True, []))
        screen.key(win, "Right")
        until(proc, lambda: screen.has_photo(win, 1) and state(True, [second]))
        click(proc, win, 500, 575)  # Remember recent images.
        until(proc, lambda: state(False, []))
    with opened(screen, binary, first, env) as (proc, win, _, _):
        time.sleep(.5)
        if not state(False, []):
            raise RuntimeError("History returned after reopening with history disabled")
        click(proc, win, 500, 575)
        until(proc, lambda: state(True, []))
        screen.key(win, "Right")
        until(proc, lambda: screen.has_photo(win, 1) and state(True, [second]))
    if not state(True, [second]):
        raise RuntimeError("Re-enabling history restored a previous path")
    print("Verified clearing history, disabled history across restart and explicit opt-in.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=TARGET / "lumaview")
    parser.add_argument("--fixtures", type=Path, required=True)
    args = parser.parse_args()
    screen = Screen()
    with tempfile.TemporaryDirectory(prefix="lumaview-toolbar-") as tmp:
        path = Path(tmp) / "LumaView/settings.toml"
        path.parent.mkdir()
        path.write_text('language="english"\ntheme="dark"\nrestore_window=false\n', encoding="utf-8")
        env = {**os.environ, "XDG_CONFIG_HOME": tmp, "GPUI_X11_SCALE_FACTOR": "1"}
        env.pop("WAYLAND_DISPLAY", None)
        still(screen, args.binary, env, args.fixtures / "browse/photo0.jpg", path)
        animated(screen, args.binary, env)
        history_controls(screen, args.binary, env, args.fixtures / "browse", path)


if __name__ == "__main__":
    from tool_env import run_local
    run_local(main)
