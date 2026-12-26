#!/usr/bin/env python3
"""Start the real desktop binary and require a frame callback after image painting."""
import argparse
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]


def report(text):
    print(text, flush=True)
    if os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as out:
            print(text, file=out)


def launch_services(app, fixture, expected):
    # Open an explicit application, without changing the default file handler.
    with tempfile.TemporaryDirectory(prefix="lumaview-open-") as tmp:
        root = Path(tmp)
        photo = root / "图 01 #.heic"
        shutil.copyfile(fixture, photo)
        output = root / "stdout.log"
        errors = root / "stderr.log"
        subprocess.run(["/usr/bin/open", "-n", "-W", "-a", app, "--stdout", output,
                        "--stderr", errors, photo, "--args", "--check-open-event"],
                       check=True, timeout=70)
        if errors.exists():
            print(errors.read_text(encoding="utf-8", errors="replace"), file=sys.stderr)
        confirmation = output.read_text(encoding="utf-8", errors="replace")
        if expected not in confirmation:
            raise SystemExit(f"Launch Services did not render the file. {confirmation}")
        report("Launch Services delivered a local HEIC URL containing Unicode, spaces and #.")
        report(confirmation.strip())


def main():
    os_name = platform.system()
    if os_name == "Darwin":
        device = subprocess.check_output([
            "xcrun", "swift", "-e",
            'import Metal; print(MTLCreateSystemDefaultDevice()?.name ?? "NO_METAL")'
        ], text=True, timeout=90).strip()
        if device == "NO_METAL":
            report("Native frame check unavailable. This runner has no Metal device.")
            print("::warning::No Metal device available on the runner. Run the native frame check on a Mac.")
            return
    parser = argparse.ArgumentParser(description=__doc__)
    name = "lumaview.exe" if os_name == "Windows" else "lumaview"
    parser.add_argument("--binary", type=Path, default=ROOT / "target/release" / name)
    binary = parser.parse_args().binary.resolve(strict=True)
    print(f"Checking {binary}", flush=True)
    fixture = ROOT / "tests/fixtures/tiles.heic"
    result = subprocess.run([binary, "--check-window", fixture], cwd=ROOT, capture_output=True, stdin=subprocess.DEVNULL,
                            encoding="utf-8", errors="replace", timeout=60)
    if result.stderr:
        print(result.stderr, file=sys.stderr)
    expected = "LumaView frame ready | 64x48 |"
    if result.returncode != 0 or expected not in result.stdout:
        raise SystemExit(f"Native frame check failed on {os_name} ({result.returncode}). {result.stdout}")
    report(result.stdout.strip())
    if os_name == "Darwin" and binary.parents[2].suffix == ".app":
        launch_services(binary.parents[2], fixture, expected)
    report("Confirmed image paint and the next frame callback. No physical screen was inspected.")


if __name__ == "__main__":
    main()
