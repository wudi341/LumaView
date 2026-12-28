#!/usr/bin/env python3
"""Verify TIFFs encoded by ImageMagick/libtiff on a dedicated, disposable X11 display."""
import argparse
import json
import os
from pathlib import Path
import statistics
import subprocess
import sys
import tempfile

from PIL import Image, ImageCms, features
from Xlib import X

ROOT = Path.cwd()
sys.path.insert(0, str(ROOT / "scripts"))
from bench_pair_x11 import digest
from bench_x11 import Screen, opened, until
from check_build import check_report
from tool_env import run_local

WIDTH, HEIGHT = 4096, 2264
PALETTE = [(192, 94, 40), (56, 200, 134), (57, 73, 200), (128, 128, 128)]
# Stored quadrant indices that should be visible in screen reading order.
ORIENTATIONS = [
    ("TopLeft", "0123"), ("TopRight", "1032"), ("BottomRight", "3210"),
    ("BottomLeft", "2301"), ("LeftTop", "0213"), ("RightTop", "2031"),
    ("RightBottom", "3120"), ("LeftBottom", "1302"),
]
# Orientation, byte order, compression, depth, layout, Display P3.
CASES = [
    (1, "lsb", "None", 8, "strips", False),
    (2, "msb", "RLE", 8, "strips", True),
    (3, "lsb", "LZW", 8, "strips", True),
    (4, "msb", "Zip", 8, "strips", False),
    (5, "lsb", "Zip", 8, "strips", True),
    (6, "msb", "LZW", 8, "strips", True),
    (7, "lsb", "RLE", 8, "strips", False),
    (8, "msb", "None", 8, "strips", False),
    (6, "lsb", "Zip", 8, "128x128", True),
    (3, "msb", "Zip", 16, "strips", True),
    (5, "lsb", "LZW", 16, "128x128", False),
    (2, "lsb", "None", 8, "planar", False),
    (6, "msb", "LZW", 16, "144x128", True),
    (4, "msb", "LZW", 16, "80x144", False),
    (7, "lsb", "Zip", 16, "planar", True),
]


def check(condition, message):
    if not condition:
        raise ValueError(message)


def chart(path):
    # Mark all four quadrants and put a one-pixel checkerboard in the center.
    # 2264 rows end partway through both a 37-row strip and a 128-row tile.
    with path.open("xb") as out:
        out.write(f"P6\n{WIDTH} {HEIGHT}\n255\n".encode())
        for y in range(HEIGHT):
            k = 0 if y < HEIGHT // 2 else 2
            row = b"".join(bytes(c) * (WIDTH // 2) for c in PALETTE[k:k+2])
            if abs(y - HEIGHT // 2 + .5) < 64:
                center = bytes([25] * 3 + [230] * 3)
                offset = 3 * (WIDTH // 2 - 64)
                row = row[:offset] + (center if y % 2 else center[::-1]) * 64 + row[offset + 384:]
            out.write(row)


def encode(source, dest, icc, case):
    orient, endian, compression, depth, layout, tagged = case
    tiled = layout not in ("strips", "planar")
    extra = (["-define", f"tiff:tile-geometry={layout}"] if tiled else
             (["-interlace", "plane"] if layout == "planar" else []))
    subprocess.run(["magick", source, "-strip", "-type", "TrueColor", "-depth", str(depth),
                    "-orient", ORIENTATIONS[orient-1][0], "-define", "tiff:rows-per-strip=37",
                    "-define", f"tiff:endian={endian}", *extra, *(["-profile", icc] if tagged else []),
                    "-compress", compression, dest], check=True, timeout=60)
    with dest.open("rb") as data:
        check(data.read(2) == (b"MM" if endian == "msb" else b"II"), "Byte order mismatch")
    with Image.open(dest) as img:
        fields = img.tag_v2
        tags = {str(n): fields[n] for n in (256, 257, 258, 259, 262, 274, 277, 278, 284, 317, 322, 323)
                if n in fields}
        check((fields[256], fields[257], fields[274]) == (WIDTH, HEIGHT, orient), "Wrong orientation")
        check(fields[258] == (depth,) * 3 and fields[262] == 2 and fields[277] == 3, "Wrong samples")
        check(fields[284] == (2 if layout == "planar" else 1), "Wrong plane count")
        check(fields[259] == {"None": 1, "Zip": 8, "RLE": 32773, "LZW": 5}[compression], "Wrong codec")
        if compression in ("Zip", "LZW"):
            check(fields[317] == 2, "Missing horizontal predictor")
        if tiled:
            check((fields[322], fields[323]) == tuple(map(int, layout.split("x"))), "Missing tile tags")
        else:
            check(fields[278] == 37, "Incorrect strip size")
        check(img.info.get("icc_profile") == (icc.read_bytes() if tagged else None), "Wrong profile")
        # Decode the entire frame independently, including tiles along both edges.
        img.load()
        check(img.size == ((HEIGHT, WIDTH) if orient >= 5 else (WIDTH, HEIGHT)), "Reference dimensions")
        corners = [img.getpixel((x, y)) for y in (1, img.height - 2) for x in (1, img.width - 2)]
        check(corners == [PALETTE[int(n)] for n in ORIENTATIONS[orient-1][1]], "Reference colors")
    return tags


def reference(icc):
    colors = Image.new("RGB", (4, 1))
    colors.putdata(PALETTE)
    transform = ImageCms.buildTransformFromOpenProfiles(str(icc), ImageCms.createProfile("sRGB"),
                                                       "RGB", "RGB", renderingIntent=1)
    return list(ImageCms.applyTransform(colors, transform).getdata())


def observe(win, expected, sharp):
    area = win.get_geometry()
    cx, cy = area.width // 2, area.height // 2
    # Check the framing separately from the contrast to record aliasing after zooming out.
    pixels = []
    # At fit the checkerboard ends before offset 48. At 1:1 it extends to 64.
    offset = 100 if sharp else 48
    for y in (cy - offset, cy + offset):
        for x in (cx - offset, cx + offset):
            raw = win.get_image(x, y, 1, 1, X.ZPixmap, 0xffffffff)
            pixels.append(tuple(raw.data[2::-1]))
    line = win.get_image(cx - 6, cy, 12, 1, X.ZPixmap, 0xffffffff).data[1::4]
    check(len(line) == 12, "Incomplete center readback")
    contrast = round(statistics.mean(abs(a - b) for a, b in zip(line, line[1:])), 3)
    delta = max(abs(a - b) for p, q in zip(pixels, expected) for a, b in zip(p, q))
    data = dict(rgb=pixels, largest_error=delta, line_contrast=contrast)
    return (delta <= 3 and (not sharp or contrast > 185)), data


def visit(screen, viewer, path, folder, expected, scale):
    cfg = folder / f"cfg-{scale}"
    (cfg / "LumaView").mkdir(parents=True)
    (cfg / "LumaView/settings.toml").write_text(
        "prefetch=false\nhistory=false\nrestore_window=false\n", encoding="utf-8")
    env = {**os.environ, "XDG_CONFIG_HOME": str(cfg), "XDG_STATE_HOME": str(cfg / "state"),
           "GPUI_X11_SCALE_FACTOR": str(scale)}
    env.pop("WAYLAND_DISPLAY", None)
    result = {"scale": scale}

    def detect(win, stage):
        ok, result[stage] = observe(win, expected, stage == "actual")
        return ok

    try:
        with opened(screen, viewer, path, env, ready=lambda win: detect(win, "fit")) as (proc, win, _, _):
            area = win.get_geometry()
            check((area.width, area.height) == (980 * scale, 680 * scale), "Unexpected window dimensions")
            until(proc, lambda: path.name in screen.name(win))
            for key, stage in (("1", "actual"), ("0", "return")):
                screen.key(win, key)
                until(proc, lambda: detect(win, stage))
    except TimeoutError as error:
        raise TimeoutError(f"Missing expected pixels at {scale}x. Last samples {result}") from error
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--viewer", type=Path, required=True)
    parser.add_argument("--sha256", required=True)
    args = parser.parse_args()
    viewer = args.viewer.resolve(strict=True)
    check(digest(viewer) == args.sha256, "Unexpected executable")
    check_report(subprocess.check_output([viewer, "--build-info"], text=True, timeout=15), "Linux")
    screen = Screen()
    display = screen.root.get_geometry()
    check(not screen.windows() and display.width >= 2100 and display.height >= 1500,
          "Use a dedicated X11 display at least 2100 by 1500")
    report = dict(sha256=args.sha256, cases=[], colors=PALETTE, pillow=Image.__version__,
                  libtiff=features.version("libtiff"), lcms=features.version("littlecms2"),
                  magick=subprocess.check_output(["magick", "-version"], text=True).splitlines()[0].split()[2])
    with tempfile.TemporaryDirectory(prefix="lumaview-interoperability-") as tmp:
        work = Path(tmp)
        source, icc = work / "pattern.ppm", work / "profile/p3.icc"
        chart(source)
        subprocess.run([ROOT / "target/release/examples/profile_chart", icc.parent],
                       check=True, timeout=60, stdout=subprocess.DEVNULL)
        report["icc_sha256"] = digest(icc)
        report["chart_sha256"] = digest(source)
        report["p3_to_srgb"] = reference(icc)
        for number, case in enumerate(CASES, 1):
            print(f"Chart {number}/{len(CASES)} {case}", file=sys.stderr, flush=True)
            folder = work / str(number)
            folder.mkdir()
            picture = folder / f"测试 {number} #.tiff"
            tags = encode(source, picture, icc, case)
            palette = report["p3_to_srgb"] if case[-1] else PALETTE
            expected = [palette[int(n)] for n in ORIENTATIONS[case[0]-1][1]]
            row = dict(case=case, tags=tags, sha256=digest(picture), expected=expected, runs=[])
            probe = subprocess.run([viewer, "--check-window", picture], capture_output=True, timeout=60)
            if probe.returncode != 0:
                row["probe_exit"] = probe.returncode
                check(row["sha256"] == digest(picture), "The original file changed")
                report["cases"].append(row)
                continue
            for scale in (1, 1.25, 2):
                row["runs"].append(visit(screen, viewer, picture, folder, expected, scale))
                check(row["sha256"] == digest(picture), "The original file changed")
            report["cases"].append(row)
    check(digest(viewer) == args.sha256, "The executable changed")
    print(json.dumps(report, indent=2, allow_nan=False), flush=True)
    check(all(len(row["runs"]) == 3 for row in report["cases"]), "One or more TIFFs failed to open")


if __name__ == "__main__":
    run_local(main)
