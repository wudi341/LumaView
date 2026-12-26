#!/usr/bin/env python3
"""Behavior checks against a built native viewer, on a dedicated X11 display."""
import argparse
import os
import shutil
import subprocess
import tempfile
import time
from pathlib import Path
from Xlib import X, error
from bench_x11 import Screen, TARGET, opened, until


def marker(win, column, red):
    geometry = win.get_geometry()
    raw = win.get_image(int(column * geometry.width), geometry.height // 2, 1, 1,
                        X.ZPixmap, 0xffffffff)
    if not raw:
        return False
    b, g, r = raw.data[:3]
    return r > 170 and g < 100 and b < 100 if red else g > 150 and r < 90 and b > 95


def visible_srgb_patches(win):
    # Reference values are from Little CMS 2.16. Sample the image in the
    # window, independently of LumaView's pixel inspector and readback code.
    reference = [(206, 87, 13), (0, 203, 128), (53, 74, 208), (128, 128, 128)]
    size = win.get_geometry()
    if size.width < 640:
        return False
    row = win.get_image(size.width // 2 - 320, size.height // 2, 640, 1, X.ZPixmap, 0xffffffff)
    if not row:
        return False
    for x, expected in zip((80, 240, 400, 560), reference):
        b, g, r = row.data[x*4:x*4+3]
        if any(abs(a - b) > 2 for a, b in zip((r, g, b), expected)):
            return False
    return True


def settings_window(screen):
    ids = screen.root.get_full_property(screen.clients, X.AnyPropertyType)
    for wid in ids.value if ids else []:
        win = screen.d.create_resource_object("window", wid)
        try:
            if screen.name(win) == "Settings" and win.get_attributes().map_state == X.IsViewable:
                return win
        except error.BadWindow:
            pass
    return None


def run(screen, binary, fixtures, root):
    # Only modify test-owned copies. Nothing here writes to the supplied fixture tree.
    album = root / "album"
    album.mkdir()
    for src in (fixtures / "browse").glob("*.jpg"):
        shutil.copyfile(src, album / src.name)
    config = root / "config/LumaView"
    config.mkdir(parents=True)
    settings = config / "settings.toml"
    settings.write_text('language="english"\nwrap=true\n', encoding="utf-8")
    env = {**os.environ, "XDG_CONFIG_HOME": str(config.parent)}
    env.pop("WAYLAND_DISPLAY", None)
    with opened(screen, binary, album, env) as (proc, win, _, _):
        def wait(check):
            return until(proc, check)

        def photo(i):
            return f"photo{i}.jpg" in screen.name(win) and screen.has_photo(win, i)

        wait(lambda: "1/24" in screen.name(win) and photo(0))
        screen.key(win, "End")
        wait(lambda: photo(23))
        screen.key(win, "Right")
        wait(lambda: photo(0))
        screen.key(win, "c")
        wait(lambda: "photo1.jpg" in screen.name(win)
             and marker(win, .25, True) and marker(win, .75, False))
        screen.key(win, "Right")
        wait(lambda: "photo2.jpg" in screen.name(win) and marker(win, .75, True))
        screen.key(win, "Escape")
        wait(lambda: photo(2))
        # A file arriving in front of the current item should keep the selection.
        shutil.copyfile(album / "photo1.jpg", album / "extra.jpg")
        wait(lambda: "4/25" in screen.name(win) and photo(2))
        (album / "extra.jpg").unlink()
        wait(lambda: "3/24" in screen.name(win) and photo(2))
        for _ in range(15):
            screen.key(win, "Right")
        wait(lambda: photo(17))
        time.sleep(.32)
        if not photo(17):
            raise AssertionError("Superseded request replaced the final image")
        damaged = album / "photo17.jpg"
        original = damaged.read_bytes()
        damaged.write_bytes(b"corrupt JPEG")
        wait(lambda: "photo17.jpg" in screen.name(win) and not screen.has_photo(win, 17))
        screen.key(win, "Right")
        wait(lambda: photo(18))
        screen.key(win, "Left")
        wait(lambda: "photo17.jpg" in screen.name(win) and not screen.has_photo(win, 18))
        damaged.write_bytes(original)
        wait(lambda: photo(17))
        screen.key(win, "comma", control=True)
        prefs = wait(lambda: settings_window(screen))
        screen.key(prefs, "Escape")
        wait(lambda: settings_window(screen) is None)
        # Reach Settings from a menu that is taller than the window.
        win.configure(width=380, height=320)
        screen.d.sync()
        wait(lambda: win.get_geometry().height == 320 and photo(17))
        screen.key(win, "F10", shift=True)
        screen.key(win, "End")
        screen.key(win, "Return")
        prefs = wait(lambda: settings_window(screen))
        # General, Shortcuts, Follow System, Light. Activating Light must
        # persist the choice, without clicking coordinates or a mouse.
        for _ in range(4):
            screen.key(prefs, "Tab")
            time.sleep(.07)
        screen.key(prefs, "Return")
        wait(lambda: 'theme = "light"' in settings.read_text(encoding="utf-8"))
        screen.key(prefs, "Escape")
        wait(lambda: settings_window(screen) is None)
        screen.key(win, "n", control=True)
        other = wait(lambda: next((w for w in screen.windows() if w != win), None))
        screen.key(other, "w", control=True)
        wait(lambda: len(screen.windows()) == 1)
    saved = settings.read_text(encoding="utf-8")
    if "photo17.jpg" not in saved:
        raise AssertionError("Recent file did not persist after a clean exit")
    patches = root / "colors"
    subprocess.run([TARGET / "examples/profile_chart", patches], check=True, stdout=subprocess.DEVNULL)
    # Do not restore the small geometry from the first test window.
    color_env = {**env, "XDG_CONFIG_HOME": str(root / "color-config")}
    with opened(screen, binary, patches / "p3.png", color_env, ready=visible_srgb_patches):
        print("Verified all four Display P3 patches against reference sRGB pixels.")
    print("Verified directory opening, wrap, comparison pixels, live changes, rapid navigation, "
          "corrupt file recovery, keyboard menu, Tab settings, a second window and recents.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=TARGET / "lumaview")
    parser.add_argument("--fixtures", type=Path)
    args = parser.parse_args()
    screen = Screen()
    with tempfile.TemporaryDirectory(prefix="lumaview-regression-") as tmp:
        root = Path(tmp)
        data = args.fixtures
        if data is None:
            data = root / "data"
            subprocess.run([TARGET / "examples/measure", data], check=True,
                           stdout=subprocess.DEVNULL)
        run(screen, args.binary, data, root)


if __name__ == "__main__":
    main()
