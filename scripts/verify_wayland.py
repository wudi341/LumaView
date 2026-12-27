#!/usr/bin/env python3
"""Check a native Wayland window under private Weston nested in a fresh Xvfb."""
import argparse
from io import BytesIO
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time

from PIL import Image
from Xlib import X, error
from bench_x11 import ROOT, Screen, TARGET, until


def weston_window(screen):
    for window in screen.root.query_tree().children:
        try:
            names = window.get_wm_class()
            if names and names[-1] == "Weston Compositor" and window.get_attributes().map_state == X.IsViewable:
                return window
        except error.BadWindow:
            continue
    return None


def read_clipboard(env, mime):
    result = subprocess.run(["wl-paste", "--no-newline", "--type", mime],
                            env=env, capture_output=True, timeout=5)
    if result.returncode != 0:
        print(f"wl-paste {mime} · {result.stderr.decode(errors='replace').strip()}")
        return b""
    return result.stdout


def stop(process):
    if process.poll() is None:
        process.terminate()
        try:
            process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait(timeout=5)


def check(screen, window, root, binary, env):
    # Send input to Weston's private X11 surface. The child itself must
    # use Wayland and cannot access an X display or its clipboard.
    env = {**env, "WAYLAND_DISPLAY": "lumaview-test", "XDG_CONFIG_HOME": str(root / "config")}
    env.pop("DISPLAY", None)
    image = root / "原图 01.png"
    shutil.copyfile(ROOT / "assets/lumaview-192.png", image)
    proc = subprocess.Popen([binary, image], env=env)
    try:
        def painted():
            size = window.get_geometry()
            raw = window.get_image(size.width // 2, size.height // 2, 1, 1, X.ZPixmap, 0xffffffff)
            if not raw:
                return False
            b, g, r = raw.data[:3]
            return b > r + 20 and b > 110

        until(proc, painted, timeout=45)
        window.set_input_focus(X.RevertToParent, X.CurrentTime)
        window.warp_pointer(120, 140)
        screen.d.sync()
        time.sleep(.25)
        screen.key(window, "c", control=True, shift=True)
        time.sleep(.5)
        path = read_clipboard(env, "text/plain")
        if path != os.fsencode(image):
            raise AssertionError(f"Unexpected Wayland path {path!r}")
        screen.key(window, "c", control=True)
        time.sleep(.4)

        def transferred():
            data = read_clipboard(env, "image/png")
            if not data:
                time.sleep(.2)
            return data

        data = until(proc, transferred)
        with Image.open(image) as source, Image.open(BytesIO(data)) as result:
            if (result.mode, result.size) != (source.mode, source.size) or result.tobytes() != source.tobytes():
                raise AssertionError("Wayland PNG did not preserve the original RGBA bytes")
        screen.key(window, "w", control=True)
        if proc.wait(timeout=10) != 0:
            raise RuntimeError("Wayland shutdown failed")
        print("Verified native Wayland window, Unicode clipboard path and all 192x192 RGBA pixels.")
    finally:
        stop(proc)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=TARGET / "lumaview")
    args = parser.parse_args()
    screen = Screen()
    if screen.root.query_tree().children:
        raise SystemExit("Run under a dedicated, empty Xvfb server.")
    with tempfile.TemporaryDirectory(prefix="lv-wl-") as tmp:
        root = Path(tmp)
        env = {**os.environ, "XDG_RUNTIME_DIR": tmp, "XDG_CACHE_HOME": str(root / "cache")}
        env.pop("WAYLAND_DISPLAY", None)
        drivers = list(Path("/usr/share/vulkan/icd.d").glob("lvp_icd*.json"))
        if drivers:
            env["VK_DRIVER_FILES"] = str(drivers[0])
        log = root / "weston.log"
        weston = subprocess.Popen([
            "weston", "--no-config", "--socket=lumaview-test", "--backend=x11-backend.so",
            "--shell=kiosk-shell.so", "--use-pixman", "--width=1100", "--height=740",
            "--idle-time=0", f"--log={log}"
        ], env=env)
        try:
            win = until(weston, lambda: (root / "lumaview-test").exists() and weston_window(screen))
            check(screen, win, root, args.binary, env)
        except Exception:
            if log.exists():
                print(log.read_text(encoding="utf-8", errors="replace"))
            raise
        finally:
            stop(weston)


if __name__ == "__main__":
    from tool_env import run_local
    run_local(main)
