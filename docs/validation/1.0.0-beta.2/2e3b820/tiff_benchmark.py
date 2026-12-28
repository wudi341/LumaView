#!/usr/bin/env python3
"""Measure two trusted builds on the same 8K tiled TIFF. Run in the checkout root."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

from PIL import Image

ROOT = Path.cwd()
sys.path[:0] = [str(ROOT / "docs/validation/1.0.0-beta.2/64de5b3"), str(ROOT / "scripts")]
from bench_pair_x11 import check_programs, digest, order
from bench_x11 import Screen
from tiff_switch import visit
from tool_env import run_local


def pixels(path):
    # Compare stored samples without relying on the viewer. Each generated
    # chart has exactly eight significant bits, including the 16-bit variant.
    result = hashlib.sha256()
    total = 0
    with subprocess.Popen(["magick", path, "-depth", "8", "RGB:-"], stdout=subprocess.PIPE) as proc:
        for block in iter(lambda: proc.stdout.read(1024 * 1024), b""):
            result.update(block)
            total += len(block)
        if proc.wait(timeout=20) or total != 8192 * 5462 * 3:
            raise ValueError("Incorrect reference raster")
    return result.hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("baseline", "candidate"):
        parser.add_argument("--" + name, required=True, type=Path)
        parser.add_argument("--" + name + "-sha256", required=True)
    parser.add_argument("--bits", type=int, choices=[8, 16], required=True)
    parser.add_argument("--cold", action="store_true", help="Check the first matching pixels at 1x")
    args = parser.parse_args()
    binaries = {"A": args.baseline.resolve(strict=True), "B": args.candidate.resolve(strict=True)}
    hashes = {"A": args.baseline_sha256, "B": args.candidate_sha256}
    check_programs(binaries, hashes)
    if hashes["A"] == hashes["B"]:
        parser.error("Choose different executables")
    screen = Screen()
    display = screen.root.get_geometry()
    if screen.windows() or display.width < 2100 or display.height < 1500:
        parser.error("Use a dedicated 24-bit X11 display at least 2100 by 1500")
    generator = ROOT / "target/release/examples/measure"
    with tempfile.TemporaryDirectory(prefix="lumaview-tiles-") as tmp:
        root = Path(tmp)
        for flag in ("tiff", "portraits"):
            subprocess.run([generator, root / flag, "--" + flag], check=True, timeout=120)
        folder = root / "photos"
        folder.mkdir()
        portrait = (root / "portraits/4000x6000.tiff").rename(folder / "4000x6000.tiff")
        source = root / "tiff/large.tiff"
        large = folder / "large.tiff"
        codec = "None" if args.bits == 8 else "Zip"
        subprocess.run(["magick", source, "-strip", "-type", "TrueColor", "-depth", str(args.bits),
                        "-define", "tiff:tile-geometry=256x256", "-compress", codec, large],
                       check=True, timeout=180, env={**os.environ, "MAGICK_THREAD_LIMIT": "1"})
        with Image.open(large) as image:
            tags = image.tag_v2
            if ((tags[256], tags[257], tags[322], tags[323]) != (8192, 5462, 256, 256)
                    or tags[258] != (args.bits,) * 3 or tags[259] != (1 if codec == "None" else 8)):
                raise ValueError("Unexpected TIFF layout")
        raster = pixels(source)
        if pixels(large) != raster:
            raise ValueError("Test pattern changed")
        if not 0 < large.stat().st_size <= 256 * 1024**2:
            raise ValueError("Expected a file within the input limit")

        def inputs():
            if set(folder.iterdir()) != {portrait, large}:
                raise ValueError("Unexpected gallery member")
            return {p.name: digest(p) for p in [portrait, large]}

        result = dict(program_sha256=hashes, input_sha256=inputs(), decoded_rgb8_sha256=raster,
                      prefetch=False, bits=args.bits, compression=codec, bytes=large.stat().st_size, passes={}, warmups={})
        if args.cold:
            # Run the regular launch procedure on copies of just the chart
            # and executable. No other picture is in the viewer's directory.
            result = json.loads(subprocess.check_output([
                sys.executable, ROOT / "scripts/bench_pair_x11.py", "--mode", "cold",
                "--chart", "tiff", "--fixtures", folder, "--blocks", "2", "--runs", "3",
                "--baseline", binaries["A"], "--baseline-sha256", hashes["A"],
                "--candidate", binaries["B"], "--candidate-sha256", hashes["B"],
            ], timeout=1800))
            if result["program_sha256"] != hashes or result["ordered_input_sha256"] != digest(large):
                raise ValueError("Inconsistent program or chart digests")
            print(json.dumps(result, indent=2, allow_nan=False))
            return
        for scale in (1, 2):
            runs = result["passes"][scale] = []
            warm = result["warmups"][scale] = []
            for i, name in enumerate(["A", "B", *order(2)]):
                print(f"{scale}x {i + 1}/10 {name}", file=sys.stderr, flush=True)
                check_programs(binaries, hashes)
                trial = root / f"{scale}-{i}"
                config = trial / "config/LumaView"
                config.mkdir(parents=True)
                (config / "settings.toml").write_text(
                    "prefetch=false\nhistory=false\nrestore_window=false\n", encoding="utf-8")
                row = visit(screen, binaries[name], portrait, large, trial, scale)
                if inputs() != result["input_sha256"]:
                    raise ValueError("Originals changed")
                (warm if i < 2 else runs).append(dict(build=name, **row))
        check_programs(binaries, hashes)
        print(json.dumps(result, indent=2, allow_nan=False))


if __name__ == "__main__":
    run_local(main)
