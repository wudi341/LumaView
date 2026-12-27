#!/usr/bin/env python3
"""Exercise delayed settings on an empty disposable X11 desktop with Openbox."""
import argparse
from contextlib import contextmanager
import fcntl
import hashlib
import os
from pathlib import Path
import re
import shutil
import signal
import stat
import subprocess
import tempfile
import time
import tomllib

from Xlib import X
from bench_x11 import Screen, opened, until
from tool_env import run_local
from verify_toolbar_x11 import Pointer
from verify_x11 import settings_window


@contextmanager
def suspended(child):
    """Stop only the viewer we launched. Let another writer finish first."""
    status = Path(f"/proc/{child.pid}/status")
    if child.poll() is not None or not re.search(
            rf"^PPid:\s+{os.getpid()}$", status.read_text(), re.MULTILINE):
        raise RuntimeError("Expected the test viewer to be a direct child")
    child.send_signal(signal.SIGSTOP)
    try:
        until(child, lambda: re.search(r"^State:\s+T", status.read_text(), re.MULTILINE))
        yield
    finally:
        child.send_signal(signal.SIGCONT)


def change_other_instance(screen, binary, album, env, first, saved, mode):
    child = subprocess.Popen([binary, album / "photo3.jpg"], env=env)
    try:
        other = until(child, lambda: next((win for win in screen.windows()
                                          if win != first and "photo3.jpg" in screen.name(win)), None))
        until(child, lambda: saved()["recent"] == [
            str(album / "photo3.jpg"), str(album / "photo0.jpg")])
        screen.key(other, "comma", control=True)
        panel = until(child, lambda: settings_window(screen))
        pointer = Pointer(screen, panel, expected=(540, 650))
        time.sleep(.3)

        def apply(x, y, enabled):
            if settings_window(screen) != panel:
                raise RuntimeError("Settings window changed")
            pointer.click(x, y)
            until(child, lambda: saved()["history"] is enabled and not saved()["recent"])

        if mode == "clear":
            apply(102, 608, True)
        else:
            apply(500, 575, False)
            if mode == "opt-back-in":
                apply(500, 575, True)
        screen.key(panel, "Escape")
        until(child, lambda: settings_window(screen) is None)
        screen.key(other, "w", control=True)
        if child.wait(timeout=8) != 0:
            raise RuntimeError("Second instance did not close cleanly")
    finally:
        if child.poll() is None:
            child.terminate()
            child.wait(timeout=5)


def check_reactivation(screen, binary, env, album, settings, saved, mode):
    """Keep the first viewer idle across an external change. Read real window pixels."""
    with opened(screen, binary, album / "photo0.jpg", env) as (child, win, _, _):
        until(child, lambda: saved()["recent"] == [str(album / "photo0.jpg")])
        if (win.get_geometry().width, win.get_geometry().height) != (980, 680):
            raise RuntimeError("Expected the standard 1x window")

        def region(x, y, width, height):
            return win.get_image(x, y, width, height, X.ZPixmap, 0xffffffff).data

        def menu():
            return region(36, 66, 278, 63)

        def notice():
            return region(390, 18, 200, 39)

        # First establish that Ctrl+Shift+R paints the list at this position.
        base = menu()
        screen.key(win, "r", control=True, shift=True)
        until(child, lambda: menu() != base)
        screen.key(win, "Escape")
        until(child, lambda: menu() == base)
        change_other_instance(screen, binary, album, env, win, saved, mode)
        until(child, lambda: screen.d.get_input_focus().focus == win)
        if saved()["recent"] or saved()["history"] is not (mode != "off"):
            raise AssertionError("The other viewer did not persist the privacy change")
        inode = settings.stat().st_ino
        # Allow the focus event and worker reply to cross the event loop.
        time.sleep(.6)
        blank = notice()
        screen.key(win, "r", control=True, shift=True)
        until(child, lambda: menu() != base or notice() != blank)
        if menu() != base or notice() == blank:
            raise AssertionError(f"Stale recent menu after reactivation in {mode}")
    if settings.stat().st_ino != inode or saved()["recent"]:
        raise AssertionError("Reading the recent menu changed settings")
    print(f"Verified {mode} in a reactivated viewer, with an empty notice and no settings write.")


def check(screen, binary, fixtures, root, mode, idle):
    album = root / "album"
    album.mkdir()
    for n in range(4):
        shutil.copyfile(fixtures / f"photo{n}.jpg", album / f"photo{n}.jpg")
    config = root / "config"
    settings = config / "LumaView/settings.toml"
    settings.parent.mkdir(parents=True)
    settings.write_text('language="english"\ntheme="light"\nhistory=true\n'
                        'restore_window=false\nfuture=37\nrecent=[]\n', encoding="utf-8")
    env = {**os.environ, "XDG_CONFIG_HOME": str(config), "GPUI_X11_SCALE_FACTOR": "1"}
    env.pop("WAYLAND_DISPLAY", None)

    def saved():
        return tomllib.loads(settings.read_text(encoding="utf-8"))

    if idle:
        check_reactivation(screen, binary, env, album, settings, saved, mode)
        return

    def verify(paths):
        data = saved()
        if (data.get("history") is not (mode != "off") or data.get("recent") != paths
                or data.get("future") != 37 or stat.S_IMODE(settings.stat().st_mode) & 0o077):
            raise AssertionError(f"Unexpected history, settings or file permissions in {mode}")

    with opened(screen, binary, album / "photo0.jpg", env) as (child, win, _, _):
        initial = [str(album / "photo0.jpg")]
        until(child, lambda: saved()["recent"] == initial)
        # Hold the existing interprocess lock until the first process stops.
        # A busy renderer can otherwise let the 220 ms save timeout elapse.
        with settings.with_name("settings.lock").open("r+b") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX)
            screen.key(win, "Right")
            until(child, lambda: "photo1.jpg" in screen.name(win) and screen.has_photo(win, 1))
            with suspended(child):
                fcntl.flock(lock, fcntl.LOCK_UN)
                if saved()["recent"] != initial:
                    raise AssertionError("The first path was already written")
                change_other_instance(screen, binary, album, env, win, saved, mode)
                verify([])
                inode = settings.stat().st_ino
        # Verify a write actually occurred after resuming, even for an empty list.
        until(child, lambda: settings.stat().st_ino != inode)
        verify([])

        # Replace only our disposable copy. A watcher reload is not a new open.
        for n in (0, 1):
            replacement = root / "replacement"
            shutil.copyfile(fixtures / f"photo{n}.jpg", replacement)
            replacement.replace(album / "photo1.jpg")
            until(child, lambda: "photo1.jpg" in screen.name(win) and screen.has_photo(win, n))
            time.sleep(.4)
            verify([])

        screen.key(win, "Right")
        until(child, lambda: "photo2.jpg" in screen.name(win) and screen.has_photo(win, 2))
        expected = [] if mode == "off" else [str(album / "photo2.jpg")]
        if expected:
            until(child, lambda: saved()["recent"] == expected)
    verify(expected)
    print(f"Verified {mode} with two instances, delayed save, file reloads and clean exits.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", required=True, type=Path)
    parser.add_argument("--fixtures", required=True, type=Path)
    args = parser.parse_args()
    screen = Screen()
    clients = screen.root.get_full_property(screen.clients, 0)
    if not clients or len(clients.value):
        raise RuntimeError("Use a fresh X11 desktop with only the window manager running")
    source = args.fixtures.resolve(strict=True) / "browse"

    def signatures():
        return [hashlib.sha256((source / f"photo{n}.jpg").read_bytes()).digest()
                for n in range(4)]

    initial = signatures()
    for mode in ("off", "clear", "opt-back-in"):
        for idle in (False, True):
            with tempfile.TemporaryDirectory(prefix="lumaview-history-") as temp:
                check(screen, args.binary.resolve(strict=True), source, Path(temp), mode, idle)
    if signatures() != initial:
        raise AssertionError("Input hashes changed")


if __name__ == "__main__":
    run_local(main)
