#!/usr/bin/env python3
"""Start the real desktop binary and require a frame callback after image painting."""
import os
from pathlib import Path
import platform
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]


def report(text):
    print(text, flush=True)
    if os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as out:
            print(text, file=out)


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
    # The Windows release is a GUI-subsystem executable, so use the console
    # build from the CLI integration test to capture the frame confirmation.
    binary = ROOT / ("target/debug/lumaview.exe" if os_name == "Windows" else "target/release/lumaview")
    fixture = ROOT / "tests/fixtures/tiles.heic"
    result = subprocess.run([binary, "--check-window", fixture], cwd=ROOT, capture_output=True,
                            encoding="utf-8", errors="replace", timeout=60)
    if result.stderr:
        print(result.stderr, file=sys.stderr)
    expected = "LumaView frame ready | 64x48 |"
    if result.returncode != 0 or expected not in result.stdout:
        raise SystemExit(f"Native frame check failed on {os_name} ({result.returncode}). {result.stdout}")
    report(result.stdout.strip())
    report("Confirmed image paint and the next frame callback. No physical screen was inspected.")


if __name__ == "__main__":
    main()
