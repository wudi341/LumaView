"""Exercise the actual per-user Inno Setup package on a clean hosted Windows VM."""
import filecmp
import os
import shutil
from pathlib import Path
import subprocess
import sys
import tempfile
import time

from windows_open_with import check_installed

ROOT = Path(__file__).resolve().parents[1]
DIST = ROOT / "dist"
EXTENSIONS = "jpg jpeg jfif jpe png apng webp bmp gif tif tiff ico avif svg".split()
CLASSES = r"Software\Classes"
PROG_ID = "LumaView.Image"
ASSOCIATION = CLASSES + "\\" + PROG_ID
UNINSTALL = (r"Software\Microsoft\Windows\CurrentVersion\Uninstall"
             r"\{AF9A15EB-F2EB-454C-AED9-9BF65216DE69}_is1")
FLAGS = ["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"]


def value(key, name=""):
    import winreg
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, key) as handle:
            return winreg.QueryValueEx(handle, name)[0]
    except FileNotFoundError:
        return None


def exists(key):
    import winreg
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, key):
            return True
    except FileNotFoundError:
        return False


def defaults():
    explorer = r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts"
    return [(value(rf"{CLASSES}\.{ext}"), value(rf"{explorer}\.{ext}\UserChoice", "ProgId"))
            for ext in EXTENSIONS]


def offers():
    return {ext for ext in EXTENSIONS
            if value(rf"{CLASSES}\.{ext}\OpenWithProgids", PROG_ID) is not None}


def main():
    if not (sys.platform == "win32" and os.environ.get("GITHUB_ACTIONS") == "true"
            and os.environ.get("LUMAVIEW_RUNNER") == "github-hosted"):
        raise SystemExit("Installation test requires a disposable GitHub-hosted Windows runner.")
    installer, = DIST.glob("LumaView-*-windows-x86_64-setup.exe")
    shortcut = Path(os.environ["APPDATA"]) / "Microsoft/Windows/Start Menu/Programs/LumaView.lnk"
    if exists(ASSOCIATION) or exists(UNINSTALL) or offers() or shortcut.exists():
        raise SystemExit("Refusing to touch a pre-existing installation or registration.")
    before = defaults()
    with tempfile.TemporaryDirectory(prefix="LumaView test ", dir=os.environ["RUNNER_TEMP"]) as tmp:
        dest = Path(tmp) / "Installed App"
        exe = dest / "LumaView.exe"
        uninstall = dest / "unins000.exe"
        try:
            subprocess.run([installer, *FLAGS, "/SP-", "/NOCLOSEAPPLICATIONS",
                            "/NORESTARTAPPLICATIONS", f"/DIR={dest}"], check=True, timeout=120)
            for name in ("LumaView.exe", "LICENSE", "THIRD_PARTY.md", "THIRD-PARTY-NOTICES.txt",
                         "RUST-COPYRIGHT.html", "README.md"):
                if not filecmp.cmp(DIST / name, dest / name, shallow=False):
                    raise RuntimeError(f"Installed file differs from the portable package: {name}")
            if not shortcut.is_file() or not uninstall.is_file() or not exists(UNINSTALL):
                raise RuntimeError("Missing Start menu entry or per-user uninstaller")
            expected = f'"{exe}" -- "%1"'
            command = value(ASSOCIATION + r"\shell\open\command")
            if not command or command.casefold() != expected.casefold():
                raise RuntimeError(f"Unexpected Open With command: {command!r}")
            if offers() != set(EXTENSIONS) or defaults() != before:
                raise RuntimeError("Missing Open With entry or unexpected default handler change")
            print(f"Verified installed payload, Start menu and {len(EXTENSIONS)} Open With entries.")
            subprocess.run([sys.executable, ROOT / "scripts/probe.py", "--binary", exe],
                           check=True, timeout=90)
            photo = Path(tmp) / "图 01 #.png"
            second = Path(tmp) / "图 2 #.avif"
            third = Path(tmp) / "图 10 #.gif"
            shutil.copyfile(ROOT / "tests/fixtures/rgb/tiles.png", photo)
            shutil.copyfile(ROOT / "tests/fixtures/tiles.avif", second)
            shutil.copyfile(ROOT / "tests/fixtures/animated/rgb.gif", third)
            check_installed(exe, (photo, second, third), PROG_ID)
        finally:
            if uninstall.is_file():
                subprocess.run([uninstall, *FLAGS], check=True, timeout=120)
        # The Inno bootstrap can finish before the temporary uninstaller.
        deadline = time.monotonic() + 20
        while exe.exists() or uninstall.exists() or shortcut.exists() or exists(UNINSTALL):
            if time.monotonic() >= deadline:
                raise RuntimeError("The installer left files or a registration behind")
            time.sleep(.2)
        if exists(ASSOCIATION) or offers() or defaults() != before:
            raise RuntimeError("Uninstaller did not restore application registrations")
        print("Verified per-user uninstall and unchanged default handlers.")


if __name__ == "__main__":
    from tool_env import run_local
    run_local(main)
