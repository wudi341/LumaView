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


def confirm_frames(output, sizes):
    if output.count("LumaView frame ready |") != len(sizes) or any(
            f"LumaView frame ready | {size} |" not in output for size in sizes):
        raise SystemExit(f"Expected one rendered window per image ({sizes}). {output}")
    report(output.strip())


def launch_services(app, fixtures, sizes):
    # Open an explicit application, without changing the default file handler.
    with tempfile.TemporaryDirectory(prefix="lumaview-open-") as tmp:
        root = Path(tmp)
        photos = []
        for n, fixture in enumerate(fixtures, 1):
            photo = root / f"图 {n:02} #{fixture.suffix}"
            shutil.copyfile(fixture, photo)
            photos.append(photo)
        output = root / "stdout.log"
        errors = root / "stderr.log"
        subprocess.run(["/usr/bin/open", "-n", "-W", "-a", app, "--stdout", output,
                        "--stderr", errors, *photos, "--args",
                        "--check-open-event" if len(photos) == 1 else "--check-open-batch"],
                       check=True, timeout=70)
        if errors.exists():
            print(errors.read_text(encoding="utf-8", errors="replace"), file=sys.stderr)
        confirmation = output.read_text(encoding="utf-8", errors="replace")
        confirm_frames(confirmation, sizes)
        report(f"Launch Services delivered {len(photos)} file URL(s) with Unicode, spaces and #.")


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
    fixtures = [ROOT / "tests/fixtures/tiles.heic", ROOT / "assets/lumaview-192.png",
                ROOT / "assets/lumaview.svg"]
    sizes = ["64x48", "192x192", "512x512"]
    for count, flag in [(1, "--check-window"), (3, "--check-windows")]:
        result = subprocess.run([binary, flag, *fixtures[:count]], cwd=ROOT, capture_output=True,
                                stdin=subprocess.DEVNULL, encoding="utf-8", errors="replace", timeout=60)
        if result.stderr:
            print(result.stderr, file=sys.stderr)
        if result.returncode != 0:
            raise SystemExit(f"Native frame check failed on {os_name} ({result.returncode}). {result.stdout}")
        confirm_frames(result.stdout, sizes[:count])
        if os_name == "Darwin" and binary.parents[2].suffix == ".app":
            launch_services(binary.parents[2], fixtures[:count], sizes[:count])
    report("Confirmed image paint and the next frame callback. No physical screen was inspected.")


if __name__ == "__main__":
    main()
