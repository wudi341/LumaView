#!/usr/bin/env python3
"""Exercise the real GTK file chooser in a private X11 or Wayland session.

Needs Xvfb, Xauth, D-Bus, Openbox, xdotool, xclip, xdg-desktop-portal,
xdg-desktop-portal-gtk, Weston and wl-clipboard. No desktop-wide settings
are changed. All application files, clipboard ownership and input are
confined to the disposable desktop.
"""
import argparse
from contextlib import ExitStack
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time
from urllib.parse import unquote, urlparse

ROOT = Path(__file__).resolve().parents[1]


def finish(process):
    if process.poll() is None:
        process.terminate()
        try:
            process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait(timeout=5)


def run(backend, binary, libexec, temp, reveal):
    root = Path(temp)
    home = root / "home"
    folders = dict(HOME=home, XDG_RUNTIME_DIR=root / "run", XDG_CONFIG_HOME=root / "config",
                   XDG_DATA_HOME=root / "data", XDG_CACHE_HOME=root / "cache",
                   XDG_STATE_HOME=root / "state")
    for folder in folders.values():
        folder.mkdir(mode=0o700)
    share = Path(libexec).parent / "share"
    env = {**os.environ, **{k: str(v) for k, v in folders.items()}, "XDG_CURRENT_DESKTOP": "GNOME",
           "GSETTINGS_BACKEND": "memory", "GTK_USE_PORTAL": "0", "XDG_SESSION_TYPE": backend,
           "XDG_DESKTOP_PORTAL_DIR": str(share / "xdg-desktop-portal/portals"),
           "XDG_DATA_DIRS": f"{share}:/usr/local/share:/usr/share"}
    env.pop("WAYLAND_DISPLAY", None)
    config = root / "config/xdg-desktop-portal"
    config.mkdir()
    (config / "portals.conf").write_text("[preferred]\ndefault=gtk\n", encoding="utf-8")
    album = home / "Pictures/相册 #1"
    album.mkdir(parents=True)
    target = album / "图 2 #.avif"
    next_image = album / "图 10 #.gif"
    other = home / "Pictures/目录 #2"
    other.mkdir()
    first_in_folder = other / "图 3 #.png"
    next_in_folder = other / "图 12 #.avif"
    for src, dest in [("rgb/tiles.png", album / "图 1 #.png"), ("tiles.avif", target),
                      ("animated/rgb.gif", next_image), ("rgb/tiles.png", first_in_folder),
                      ("tiles.avif", next_in_folder)]:
        shutil.copyfile(ROOT / "tests/fixtures" / src, dest)

    def hashes():
        return {p.relative_to(home): hashlib.sha256(p.read_bytes()).digest()
                for folder in (album, other) for p in folder.iterdir()}

    before = hashes()
    outer = env.copy()
    with ExitStack() as stack:
        def start(name, *command, data=None):
            log = stack.enter_context((root / f"{name}.log").open("wb"))
            proc = subprocess.Popen(command, cwd=home, env=env, stdout=log, stderr=log,
                                    stdin=subprocess.DEVNULL if data is None else subprocess.PIPE)
            stack.callback(finish, proc)
            if data is not None:
                proc.stdin.write(data)
                proc.stdin.close()
            return proc

        def xdo(*args):
            return subprocess.check_output(["xdotool", *args], env=outer, timeout=12,
                                           encoding="utf-8").strip()

        def keys(chord):
            xdo("key", "--clearmodifiers", chord)
            time.sleep(.22)

        def write(text):
            command = (["wl-copy", "--foreground", "--type", "text/plain;charset=utf-8"]
                       if backend == "wayland" else ["xclip", "-quiet", "-selection", "clipboard", "-in"])
            start("clipboard", *command, data=os.fsencode(text))
            time.sleep(.15)

        def clipboard(mime):
            command = (["wl-paste", "--no-newline", "--type", mime] if backend == "wayland"
                       else ["xclip", "-selection", "clipboard", "-out", "-target", mime])
            return subprocess.check_output(command, env=env, timeout=5)

        def verify_selection(expected):
            write("no selection")
            keys("ctrl+shift+c")
            time.sleep(.3)
            mime = "text/plain" if backend == "wayland" else "UTF8_STRING"
            if clipboard(mime) != os.fsencode(expected):
                raise RuntimeError(f"Unexpected selection. Expected {expected.name}")

        def portal_requests():
            log = (root / "xdg-desktop-portal.log").read_text(errors="replace")
            return log.count("Handling OpenFile")

        def open_dialog(chord):
            # A nested Weston desktop can take longer to give a new window
            # keyboard focus than X11. Only retry the initial shortcut,
            # while the portal has received no requests at all.
            before = portal_requests()
            keys(chord)
            deadline = time.monotonic() + 12
            retry = time.monotonic() + 2
            while portal_requests() == before:
                now = time.monotonic()
                if viewer.poll() is not None or now > deadline:
                    raise RuntimeError(f"No portal request for {chord} on {backend}")
                if backend == "wayland" and before == 0 and now >= retry:
                    keys(chord)
                    retry = now + 2
                time.sleep(.08)
            # The dialog is mapped after the request reaches the portal.
            time.sleep(.8)

        def choose(chord, path):
            open_dialog(chord)
            directory = path.is_dir()
            if directory:
                # The GTK Recent view can keep Select disabled even after
                # the location has autocompleted. Start in the test home.
                keys("alt+Home")
                time.sleep(.45)
            write(str(path) + "/" if directory else path)
            keys("ctrl+l")
            keys("ctrl+a")
            keys("ctrl+v")
            time.sleep(.4)
            keys("Return")
            time.sleep(1)

        start("openbox", "openbox", "--sm-disable")
        time.sleep(.5)
        if backend == "wayland":
            start("weston", "weston", "--no-config", "--socket=lv-test", "--backend=x11-backend.so",
                  "--shell=desktop-shell.so", "--use-pixman", "--width=1280", "--height=900", "--idle-time=0")
            host = xdo("search", "--sync", "--onlyvisible", "--class", "Weston Compositor").splitlines()[0]
            xdo("windowactivate", "--sync", host)
            xdo("mousemove", "--window", host, "120", "140")
            env["WAYLAND_DISPLAY"] = "lv-test"
            env.pop("DISPLAY")
        env["GDK_BACKEND"] = backend
        for program, service in [
            ("xdg-permission-store", "org.freedesktop.impl.portal.PermissionStore"),
            ("xdg-desktop-portal-gtk", "org.freedesktop.impl.portal.desktop.gtk"),
            ("xdg-desktop-portal", "org.freedesktop.portal.Desktop"),
        ]:
            start(program, Path(libexec) / program, "-v")
            subprocess.run(["gdbus", "wait", "--session", "--timeout", "10", service],
                           check=True, env=env, timeout=15)
        if reveal == "thunar":
            start("thunar", "thunar", "--daemon")
            subprocess.run(["gdbus", "wait", "--session", "--timeout", "10", "org.freedesktop.FileManager1"],
                           check=True, env=env, timeout=15)
        viewer = start("viewer", binary)
        if backend == "x11":
            win = xdo("search", "--sync", "--all", "--onlyvisible", "--pid", str(viewer.pid),
                      "--name", "^LumaView$").splitlines()[0]
            xdo("windowactivate", "--sync", win)
            time.sleep(.4)
        choose("ctrl+o", target)
        verify_selection(target)
        if reveal == "thunar":
            keys("ctrl+e")
            time.sleep(1.6)
            if backend == "x11":
                manager = xdo("search", "--sync", "--onlyvisible", "--class", "thunar").splitlines()[0]
                xdo("windowactivate", "--sync", manager)
            keys("ctrl+c")
            time.sleep(.35)
            entries = clipboard("text/uri-list").decode("utf-8").strip().splitlines()
            if len(entries) != 1 or not Path(unquote(urlparse(entries[0]).path)).samefile(target):
                raise RuntimeError("File manager did not select the requested photo")
            print(f"Verified selected Thunar file on {backend}.")
            keys("ctrl+w")
            time.sleep(.5)
            if backend == "x11":
                xdo("windowactivate", "--sync", win)
        open_dialog("ctrl+shift+o")
        keys("Escape")
        time.sleep(.5)
        verify_selection(target)
        keys("Right")
        time.sleep(.5)
        verify_selection(next_image)
        # Confirm the catalog changes to a different folder and starts
        # with the natural first name, even after a cancelled request.
        choose("ctrl+shift+o", other)
        verify_selection(first_in_folder)
        keys("Right")
        time.sleep(.5)
        verify_selection(next_in_folder)
        keys("ctrl+w")
        if viewer.wait(timeout=8) != 0 or hashes() != before:
            raise RuntimeError("Viewer shutdown or source integrity check failed")
        if portal_requests() != 3:
            raise RuntimeError("Expected three actual XDG FileChooser requests")
        print(f"Verified {backend} portal file and folder selection, cancellation, natural order and original hashes.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=ROOT / "target/release/lumaview")
    parser.add_argument("--libexec", type=Path, default=Path("/usr/libexec"))
    parser.add_argument("--thunar", action="store_true", help="Also verify the selected file in Thunar")
    args = parser.parse_args()
    for backend in ["x11", "wayland"]:
        with tempfile.TemporaryDirectory(prefix="lv-portals-") as tmp:
            subprocess.run([
                "xvfb-run", "-a", "-s", "-screen 0 1440x960x24 -nolisten tcp",
                "dbus-run-session", "--", sys.executable, "-c",
                "import sys, verify_portal; verify_portal.run(*sys.argv[1:])", backend,
                args.binary.resolve(strict=True), args.libexec.resolve(strict=True), tmp,
                "thunar" if args.thunar else "none",
            ], env={**os.environ, "HOME": tmp, "XDG_CONFIG_HOME": f"{tmp}/bus-config",
                    "XDG_DATA_HOME": f"{tmp}/bus-data", "XDG_CACHE_HOME": f"{tmp}/bus-cache"},
                cwd=ROOT / "scripts", check=True, timeout=90)


if __name__ == "__main__":
    from tool_env import run_local
    run_local(main)
