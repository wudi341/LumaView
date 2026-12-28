#!/usr/bin/env python3
"""Behavior checks against a built native viewer, on a dedicated X11 display."""
import argparse
import hashlib
import os
import re
import shutil
import subprocess
import tempfile
import time
import tomllib
from pathlib import Path
from Xlib import X, error
from bench_x11 import ROOT, Screen, TARGET, opened, until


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


def center_rgb(window):
    size = window.get_geometry()
    data = window.get_image(size.width // 2, size.height // 2, 1, 1, X.ZPixmap, 0xffffffff)
    return data.data[:3][::-1] if data else bytes(3)


def verify_transparency(screen, binary, env, file):
    def painted(win):
        r, g, b = center_rgb(win)
        return r > g + 45 and g > b + 5

    with opened(screen, binary, file, env, ready=painted) as (proc, win, _, _):
        before = center_rgb(win)
        screen.key(win, "1")
        until(proc, lambda: screen.sharp(win))
        after = center_rgb(win)
        if any(abs(a - b) > 1 for a, b in zip(before, after)):
            raise AssertionError(f"PNG opacity changed from {list(before)} to {list(after)}")
        print(f"Verified 1:1 detail without a second alpha blend. Center RGB {list(after)}.")


def verify_dpi(screen, binary, fixtures, root):
    desktop = screen.root.get_geometry()
    if desktop.width < 2100 or desktop.height < 1500:
        raise RuntimeError("Use a dedicated X11 desktop of at least 2100 x 1500 for --check-dpi")
    png = root / "png"
    subprocess.run([TARGET / "examples/measure", png, "--png"], check=True)
    tiff = root / "tiff"
    subprocess.run([TARGET / "examples/measure", tiff, "--tiff"], check=True)
    strip_image = tiff / "large.tiff"
    with strip_image.open("rb") as f:
        original = hashlib.file_digest(f, "sha256").digest()
    for dpi in (1, 1.25, 1.5, 1.75, 2):
        expected = (round(980 * dpi), round(680 * dpi))
        for photo in (fixtures / "large/large.jpg", png / "large.png", strip_image):
            print(f"Checking {photo.name} at {dpi}x", flush=True)
            env = {**os.environ, "GPUI_X11_SCALE_FACTOR": str(dpi),
                   "XDG_CONFIG_HOME": str(root / f"config-{dpi}-{photo.suffix}")}
            env.pop("WAYLAND_DISPLAY", None)
            if photo.suffix == ".jpg":
                check = subprocess.run([binary, "--check-window", photo], env=env, capture_output=True,
                                       encoding="utf-8", errors="replace", timeout=50, check=True)
                # 1/8 IDCT covers 1x. The 1/4 output at 1.25x is more than
                # 1.5 times the viewport and gets reduced before upload.
                texture = {1: "1024x683", 1.25: "1225x817"}.get(dpi, "2048x1366")
                marker = f"LumaView initial raster | {texture} | {expected[0]}x{expected[1]} | {dpi}"
                if marker not in check.stdout:
                    raise AssertionError(f"Incorrect first texture for {dpi}x {check.stdout}")
            with opened(screen, binary, photo, env) as (proc, win, _, _):
                size = win.get_geometry()
                if (size.width, size.height) != expected or screen.sharp(win):
                    raise AssertionError(f"Unexpected fit view for {photo.name} at {dpi}x")
                screen.key(win, "1")
                until(proc, lambda: screen.sharp(win))
                screen.key(win, "0")
                until(proc, lambda: not screen.sharp(win) and screen.has_photo(win, 0))
        print(f"Verified fit, 1:1 fine lines and fit again for JPEG, PNG and TIFF at {dpi}x {expected}.")
    with strip_image.open("rb") as f:
        if hashlib.file_digest(f, "sha256").digest() != original:
            raise AssertionError("The large TIFF changed while viewing it")
    verify_rapid_fit(screen, binary, root)
    if shutil.which("strace"):
        verify_fit_reads(screen, binary, root)
        verify_mixed_reads(screen, binary, root)


def check_one_pass(trace, size, label, allowance=65536):
    matches = re.findall(r"\)\s+=\s+(\d+)$", trace.read_text(encoding="utf-8"), re.M)
    consumed = sum(map(int, matches))
    # Require a positive control. Small decoder lookbacks can reread bytes.
    if abs(consumed - size) > allowance or not matches:
        raise AssertionError(f"Read {consumed} bytes for a {size}-byte {label}")
    print(f"Verified one pass for {label}. File size {size} bytes, reads returned {consumed} bytes.")


def verify_mixed_reads(screen, binary, root):
    """A large previous photo must not trigger a second read of a smaller JPEG."""
    folder = root / "mixed"
    subprocess.run([TARGET / "examples/measure", folder, "--mixed", "4"], check=True)
    album = folder / "browse"
    path = album / "photo2.jpg"
    original = hashlib.sha256(path.read_bytes()).digest()
    size = path.stat().st_size
    (folder / "LumaView").mkdir()
    (folder / "LumaView/settings.toml").write_text(
        "prefetch=false\nhistory=false\nrestore_window=false\n", encoding="utf-8")
    env = {**os.environ, "GPUI_X11_SCALE_FACTOR": "2", "XDG_CONFIG_HOME": str(folder)}
    env.pop("WAYLAND_DISPLAY", None)
    trace = folder / "reads.log"
    prefix = ["strace", "-qq", "-f", "-P", path, "-s", "0", "-e", "trace=read,pread64", "-o", trace]
    with opened(screen, binary, album / "photo0.jpg", env, prefix=prefix) as (proc, win, _, _):
        until(proc, lambda: "(1/4)" in screen.name(win))
        for i in (1, 2):
            screen.key(win, "Right")
            until(proc, lambda: screen.name(win).startswith(f"photo{i}.jpg ") and screen.has_photo(win, i))
        time.sleep(.8)
        if not screen.has_photo(win, 2) or not screen.name(win).startswith("photo2.jpg "):
            raise AssertionError("Lost the selected photo after paging")
    # A second format probe would reread 64 KiB even if no refinement ran.
    check_one_pass(trace, size, "1080p JPEG after 4K at 2x", allowance=4096)
    if hashlib.sha256(path.read_bytes()).digest() != original:
        raise AssertionError("The JPEG changed during mixed browsing")


def verify_fit_reads(screen, binary, root):
    """A subpixel fit error used to trigger a second full PNG decode."""
    folder = root / "png4k"
    subprocess.run([TARGET / "examples/measure", folder, "--png-4k"], check=True)
    path = folder / "large.png"
    size = path.stat().st_size
    original = hashlib.sha256(path.read_bytes()).digest()
    for scale in (1, 1.25, 1.5, 1.75, 2):
        cfg = root / f"fit-{scale}"
        (cfg / "LumaView").mkdir(parents=True)
        (cfg / "LumaView/settings.toml").write_text(
            "prefetch=false\nhistory=false\nrestore_window=false\n", encoding="utf-8")
        env = {**os.environ, "GPUI_X11_SCALE_FACTOR": str(scale), "XDG_CONFIG_HOME": str(cfg)}
        env.pop("WAYLAND_DISPLAY", None)
        trace = cfg / "reads.log"
        prefix = ["strace", "-qq", "-f", "-P", path, "-s", "0", "-e", "trace=read,pread64", "-o", trace]
        with opened(screen, binary, path, env, prefix=prefix) as (_, win, _, _):
            # Wait past resize debounce so an unnecessary refinement is observable.
            time.sleep(1.7)
            area = win.get_geometry()
            if (area.width, area.height) != (round(980 * scale), round(680 * scale)) or not screen.has_photo(win, 0):
                raise AssertionError(f"Unexpected 4K PNG fit at {scale}x")
        check_one_pass(trace, size, f"4K PNG at {scale}x")
        if hashlib.sha256(path.read_bytes()).digest() != original:
            raise AssertionError("The PNG changed while viewing it")


def verify_rapid_fit(screen, binary, root):
    """Compare a settled burst with an independent direct open, including high frequencies."""
    album = root / "burst"
    subprocess.run([TARGET / "examples/measure", album, "--large", "4"], check=True)
    source = album / "browse"
    # Both the initial and intermediate images have red centers. Green can
    # only be the last file. Disable speculative hits for this exercise.
    shutil.copyfile(source / "photo0.jpg", source / "photo1.jpg")
    (source / "photo3.jpg").replace(source / "photo2.jpg")

    def patch(win):
        size = win.get_geometry()
        raw = win.get_image(size.width // 5, size.height // 4, 192, 96, X.ZPixmap, 0xffffffff)
        if not raw:
            raise AssertionError("Could not sample the image texture")
        return raw.data

    for dpi in (1.25, 2):
        config = root / f"burst-{dpi}"
        (config / "LumaView").mkdir(parents=True)
        (config / "LumaView/settings.toml").write_text(
            "prefetch=false\nhistory=false\nrestore_window=false\n", encoding="utf-8")
        env = {**os.environ, "GPUI_X11_SCALE_FACTOR": str(dpi), "XDG_CONFIG_HOME": str(config)}
        env.pop("WAYLAND_DISPLAY", None)
        with opened(screen, binary, source / "photo2.jpg", env,
                    ready=lambda w: screen.has_photo(w, 1)) as (_, win, _, _):
            expected = patch(win)
        with opened(screen, binary, source / "photo0.jpg", env) as (proc, win, _, _):
            until(proc, lambda: "(1/3)" in screen.name(win))
            screen.key(win, "Right")
            screen.key(win, "Right")
            until(proc, lambda: "photo2.jpg" in screen.name(win) and screen.has_photo(win, 1))
            first = patch(win)
            start = time.monotonic()
            until(proc, lambda: patch(win) == expected)
            delay = time.monotonic() - start
            screen.key(win, "1")
            until(proc, lambda: screen.sharp(win))
            screen.key(win, "0")
            until(proc, lambda: patch(win) == expected)
        print(f"Verified 192x96 fit patch after paging and 1:1 at {dpi}x, "
              f"intermediate preview seen={first != expected}, settled after {delay:.3f} s.")


def animation_channel(window):
    size = window.get_geometry()
    data = window.get_image(size.width // 2, size.height // 2, 1, 1, X.ZPixmap, 0xffffffff)
    if not data:
        return None
    rgb = data.data[:3][::-1]
    if max(rgb) < 240 or sum(rgb) > 265:
        return None
    return rgb.index(max(rgb))


def verify_animation(screen, binary, env, filename):
    path = ROOT / "tests/fixtures/animated" / filename
    with opened(screen, binary, path, env, ready=lambda w: animation_channel(w) is not None) as (proc, win, _, _):
        for channel in range(3):
            until(proc, lambda: animation_channel(win) == channel)
        screen.key(win, "p")
        time.sleep(.25)
        paused = animation_channel(win)
        time.sleep(.35)
        if paused is None or animation_channel(win) != paused:
            raise AssertionError(f"Playback did not pause in {filename}")
        screen.key(win, "n")
        until(proc, lambda: animation_channel(win) == (paused + 1) % 3)
        screen.key(win, "b")
        until(proc, lambda: animation_channel(win) == paused)
        print(f"Verified playback, pause and stepping in both directions for {filename}.")


def verify_bulk_changes(screen, binary, env, fixtures, root):
    def burst(album):
        for index in range(320):
            shutil.copyfile(fixtures / "scan/image1.jpg", album / f"z{index}.jpg")

    album = root / "zoom"
    album.mkdir()
    path = album / "large.jpg"
    shutil.copyfile(fixtures / "large/large.jpg", path)
    with opened(screen, binary, path, env) as (proc, win, _, _):
        screen.key(win, "1")
        until(proc, lambda: screen.sharp(win))
        burst(album)
        until(proc, lambda: "1/321" in screen.name(win))
        # Allow the debounced rescan and any unwanted fit decode to finish.
        time.sleep(.85)
        if not screen.sharp(win):
            raise AssertionError("Unrelated file changes reset the original-size view")

    album = root / "replace"
    album.mkdir()
    path = album / "one.jpg"
    replacement = root / "replacement.jpg"
    shutil.copyfile(fixtures / "browse/photo0.jpg", path)
    shutil.copyfile(fixtures / "browse/photo1.jpg", replacement)
    # Pad after JPEG EOI in private test copies to keep length and mtime identical.
    length = max(path.stat().st_size, replacement.stat().st_size)
    for photo in [path, replacement]:
        with photo.open("ab") as file:
            file.truncate(length)
    old = path.stat()
    os.utime(replacement, ns=(old.st_atime_ns, old.st_mtime_ns))
    with opened(screen, binary, path, env) as (proc, win, _, _):
        # Verify the subscription is active before replacing the selected file.
        shutil.copyfile(fixtures / "scan/image1.jpg", album / "z0.jpg")
        until(proc, lambda: "1/2" in screen.name(win))
        burst(album)
        replacement.replace(path)
        until(proc, lambda: "1/321" in screen.name(win) and screen.has_photo(win, 1))
    print("Verified original-size zoom and same-size, same-mtime replacement during bulk changes.")


def verify_shared_settings(screen, binary, env, fixtures, root):
    config = root / "shared-config"
    settings = config / "LumaView/settings.toml"
    settings.parent.mkdir(parents=True)
    settings.write_text("history=true\nfuture=23\n", encoding="utf-8")
    shared = {**env, "XDG_CONFIG_HOME": str(config)}
    album = fixtures / "browse"

    def saved():
        return tomllib.loads(settings.read_text(encoding="utf-8"))

    with opened(screen, binary, album / "photo0.jpg", shared) as (proc, win, _, _):
        until(proc, lambda: str(album.resolve() / "photo0.jpg") in saved().get("recent", []))
        # An independent viewer joins and exits while the first stays alive.
        child = subprocess.Popen([binary, album / "photo3.jpg"], env=shared)
        try:
            other = until(child, lambda: next((w for w in screen.windows()
                                               if w != win and "photo3.jpg" in screen.name(w)), None))
            until(child, lambda: str(album.resolve() / "photo3.jpg") in saved().get("recent", []))
            screen.key(other, "w", control=True)
            if child.wait(timeout=8) != 0:
                raise AssertionError("Unclean exit from second process")
        finally:
            if child.poll() is None:
                child.terminate()
                child.wait(timeout=5)
        screen.key(win, "Right")
        until(proc, lambda: screen.has_photo(win, 1))
        until(proc, lambda: len(saved().get("recent", [])) == 3)
        if saved().get("future") != 23:
            raise AssertionError("Unknown setting was dropped")
        # Simulate a concurrent privacy change in this private config only.
        settings.write_text('theme="dark"\nhistory=false\nfuture=23\n', encoding="utf-8")
        screen.key(win, "Right")
        until(proc, lambda: screen.has_photo(win, 2))
        until(proc, lambda: "recent" in saved())
    last = saved()
    if last["theme"] != "dark" or last["history"] or last["recent"] or last.get("future") != 23:
        raise AssertionError("A stale process restored settings or paths after a privacy change")
    print("Verified two viewer processes preserve new settings and respect disabled history.")


def settings_window(screen, title="Settings"):
    ids = screen.root.get_property(screen.clients, X.AnyPropertyType, 0, 1024)
    for wid in ids.value if ids else []:
        win = screen.d.create_resource_object("window", wid)
        try:
            if screen.name(win) == title and win.get_attributes().map_state == X.IsViewable:
                return win
        except error.BadWindow:
            pass
    return None


def verify_settings_recovery(screen, binary, env, fixtures, root):
    config = root / "recovery"
    settings = config / "LumaView/settings.toml"
    settings.parent.mkdir(parents=True)
    clean = 'language="english"\nhistory=false\nrestore_window=false\nfuture=27\n'
    settings.write_text(clean, encoding="utf-8")

    def warning(window):
        size = window.get_geometry()
        data = window.get_image(0, size.height - 48, size.width, 48, X.ZPixmap, 0xffffffff)
        if not data:
            raise AssertionError("Cannot inspect settings footer")
        # Both themes use warm red text for the save warning.
        return sum(r > g + 52 and g >= b for b, g, r in
                   zip(data.data[::4], data.data[1::4], data.data[2::4])) > 40

    isolated = {**env, "XDG_CONFIG_HOME": str(config)}
    with opened(screen, binary, fixtures / "browse/photo0.jpg", isolated) as (proc, win, _, _):
        screen.key(win, "comma", control=True)
        panel = until(proc, lambda: settings_window(screen))
        for _ in range(4):
            screen.key(panel, "Tab")
            time.sleep(.07)
        if warning(panel):
            raise AssertionError("Unexpected settings warning before test")
        invalid = "theme = ["
        settings.write_text(invalid, encoding="utf-8")
        screen.key(panel, "Return")
        # No further input before the writer reports failure.
        until(proc, lambda: warning(panel), timeout=6)
        if settings.read_text(encoding="utf-8") != invalid:
            raise AssertionError("Invalid user settings were overwritten")
        settings.write_text(clean, encoding="utf-8")
        screen.key(panel, "Tab")
        time.sleep(.08)
        screen.key(panel, "Return")
        until(proc, lambda: 'theme = "dark"' in settings.read_text(encoding="utf-8"))
        until(proc, lambda: not warning(panel), timeout=6)
        if tomllib.loads(settings.read_text(encoding="utf-8")).get("future") != 27:
            raise AssertionError("Recovery lost a newer setting")
        screen.key(panel, "Escape")
        until(proc, lambda: settings_window(screen) is None)
    print("Verified save warning appearance, file preservation and recovery without further input.")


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
    verify_bulk_changes(screen, binary, color_env, fixtures, root)
    verify_shared_settings(screen, binary, color_env, fixtures, root)
    verify_settings_recovery(screen, binary, color_env, fixtures, root)
    with opened(screen, binary, patches / "p3.png", color_env, ready=visible_srgb_patches):
        print("Verified all four Display P3 patches against reference sRGB pixels.")
    verify_transparency(screen, binary, color_env, patches / "alpha.png")
    for name in ["rgb.apng", "rgb.gif", "rgb.webp"]:
        verify_animation(screen, binary, color_env, name)
    print("Verified directory opening, wrap, comparison pixels, live changes, rapid navigation, "
          "corrupt file recovery, keyboard menu, Tab settings, a second window and recents.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=TARGET / "lumaview")
    parser.add_argument("--fixtures", type=Path)
    parser.add_argument("--check-dpi", action="store_true")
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
        if args.check_dpi:
            verify_dpi(screen, args.binary, data, root)


if __name__ == "__main__":
    from tool_env import run_local
    run_local(main)
