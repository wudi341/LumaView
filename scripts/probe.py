#!/usr/bin/env python3
"""Start the real desktop binary and require a frame callback after image painting."""
import argparse
import hashlib
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tempfile
import time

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


def formats(binary):
    """Require the packaged application to present each format in a fresh process."""
    build = subprocess.check_output([binary, "--build-info"], text=True, timeout=15).splitlines()
    if ("heic=true" in build) == ("heic=false" in build):
        raise RuntimeError("Missing or inconsistent HEIC build information")
    generator = ROOT / "target/release/examples" / ("measure.exe" if platform.system() == "Windows"
                                                  else "measure")
    fixtures = ROOT / "tests/fixtures"
    with tempfile.TemporaryDirectory(prefix="lumaview-formats-") as tmp:
        album = Path(tmp) / "图片 # 01"
        subprocess.run([generator, album, "--formats"], timeout=60, check=True)
        samples = [
            (album / "sample.bmp", "79x53"),
            (album / "sample.tiff", "79x53"),
            (fixtures / "rgb/tiled-16.tiff", "128x208"),
            (album / "portrait.JPG", "53x79"),
            (fixtures / "jpeg/progressive.jpg", "65x49"),
            (fixtures / "animated/rgb.apng", "64x48"),
            (fixtures / "animated/rgb.gif", "64x48"),
            (fixtures / "animated/rgb.webp", "64x48"),
            (fixtures / "rgb/tiles.png", "64x48"),
            (fixtures / "tiles.heic", "64x48" if "heic=true" in build else None),
            (ROOT / "packaging/windows/lumaview.ico", "256x256"),
        ]
        # The base probe already checks AVIF, PNG and SVG.
        damaged = album / "damaged.jpg"
        damaged.write_bytes(b"\xff\xd8\xff\xe0")
        oversized = album / "oversized.gif"
        oversized.write_bytes(b"GIF89a\xff\xff\xff\xff\x00\x00\x00;")
        samples.extend([(damaged, None), (oversized, None)])
        for path, size in samples:
            before = hashlib.sha256(path.read_bytes()).digest()
            result = subprocess.run([binary, "--check-window", path], cwd=ROOT,
                                    stdin=subprocess.DEVNULL, capture_output=True,
                                    encoding="utf-8", errors="replace", timeout=60)
            if hashlib.sha256(path.read_bytes()).digest() != before:
                raise RuntimeError(f"Source changed: {path.name}")
            if size is None:
                if (result.returncode != 1 or "Image failed to load" not in result.stderr
                        or "LumaView frame ready" in result.stdout):
                    raise RuntimeError(f"Unexpected invalid-file result: {path.name} {result}")
                report(f"Rejected {path.name} with an image error and no successful frame.")
            else:
                if result.returncode:
                    raise RuntimeError(f"Failed to open {path.name}: {result.stderr}")
                confirm_frames(result.stdout, [size])
                report(f"Verified {path.name} at {size}, source unchanged.")

        # A good frame in one window must not mark an incomplete group as
        # successful. Also check the non-decoder gallery failure path.
        single = album / "one"
        single.mkdir()
        shutil.copyfile(album / "sample.bmp", single / "only.bmp")
        for args, error in [
            (["--check-windows", single / "only.bmp", damaged], "Image failed to load"),
            (["--check-gallery", "0", single], "Gallery measurement stopped"),
        ]:
            result = subprocess.run([binary, *args], cwd=ROOT, stdin=subprocess.DEVNULL,
                                    capture_output=True, encoding="utf-8", errors="replace", timeout=60)
            if result.returncode != 1 or error not in result.stderr:
                raise RuntimeError(f"Invalid status for {args[0]}: {result}")
            report(f"Verified failure status for incomplete {args[0]}.")


def launch_services(app, fixtures, sizes, running=False):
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
        command = ["/usr/bin/open", "-n", "-W", "-a", app, "--stdout", output, "--stderr", errors]
        if running:
            # Wait for the welcome window, then use a separate invocation
            # without -n. Only callbacks in the original process count.
            process = subprocess.Popen([*command, "--args", "--check-open-batch"])
            try:
                until = time.monotonic() + 25
                while time.monotonic() < until and process.poll() is None:
                    if output.exists() and b"LumaView waiting for files" in output.read_bytes():
                        break
                    time.sleep(.05)
                else:
                    raise RuntimeError("No active macOS welcome window")
                subprocess.run(["/usr/bin/open", "-a", app, *photos], check=True, timeout=15)
            finally:
                process.wait(timeout=70)
            if process.returncode:
                raise RuntimeError("The initial Launch Services request failed")
        else:
            subprocess.run([*command, *photos, "--args",
                            "--check-open-event" if len(photos) == 1 else "--check-open-batch"],
                           check=True, timeout=70)
        if errors.exists():
            print(errors.read_text(encoding="utf-8", errors="replace"), file=sys.stderr)
        confirmation = output.read_text(encoding="utf-8", errors="replace")
        confirm_frames(confirmation, sizes)
        state = "to a running window" if running else "at startup"
        report(f"Launch Services delivered {len(photos)} file URL(s) with Unicode, spaces and # {state}.")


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
    parser.add_argument("--formats", action="store_true",
                        help="Verify more codecs, orientation, damaged and oversized inputs")
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    print(f"Checking {binary}", flush=True)
    fixtures = [ROOT / "tests/fixtures/tiles.avif", ROOT / "assets/lumaview-192.png",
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
            if count == 3:
                launch_services(binary.parents[2], fixtures, sizes, running=True)
    if args.formats:
        formats(binary)
    report("Confirmed image paint and the next frame callback. No physical screen was inspected.")


if __name__ == "__main__":
    from tool_env import run_local
    run_local(main)
