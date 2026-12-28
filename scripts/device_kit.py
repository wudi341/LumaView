#!/usr/bin/env python3
"""Build a local, offline image kit for physical-device testing. No application is bundled."""
import argparse
import hashlib
from pathlib import Path
import platform
import re
import shutil
import subprocess
import tempfile
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

from bench_pair_x11 import digest
from check_build import ROOT, check_report
from tool_env import run_local

FOLDER = "LumaView-device-kit"
# Every input is a project asset or generated from code in this checkout.
# Keep the example names independent of the machine, locale and checkout path.
IMAGES = {
    "01 顺序与对比/图 1 #.png": ("tests/fixtures/rgb/tiles.png", "64x48"),
    "01 顺序与对比/图 2 #.png": ("assets/lumaview-192.png", "192x192"),
    "01 顺序与对比/图 10 #.png": ("generated/png/large.png", "3840x2160"),
    "02 细节/1920 × 1080.jpg": ("generated/photos/1920x1080.jpg", "1920x1080"),
    "02 细节/3840 × 2160.jpg": ("generated/photos/3840x2160.jpg", "3840x2160"),
    "02 细节/8192 × 5462.jpg": ("generated/photos/8192x5462.jpg", "8192x5462"),
    "03 动画/RGB.apng": ("tests/fixtures/animated/rgb.apng", "64x48"),
    "03 动画/RGB.gif": ("tests/fixtures/animated/rgb.gif", "64x48"),
    "03 动画/RGB.webp": ("tests/fixtures/animated/rgb.webp", "64x48"),
    "04 格式/EXIF 6.jfif": ("generated/formats/portrait.JPG", "53x79"),
    "04 格式/渐进 JPEG.jpe": ("tests/fixtures/jpeg/progressive.jpg", "65x49"),
    "04 格式/两色.avif": ("tests/fixtures/tiles.avif", "64x48"),
    "04 格式/两色.heic": ("tests/fixtures/tiles.heic", None),
    "04 格式/渐变.bmp": ("generated/formats/sample.bmp", "79x53"),
    "04 格式/渐变.tiff": ("generated/formats/sample.tiff", "79x53"),
    "04 格式/图标.ico": ("packaging/windows/lumaview.ico", "256x256"),
    "04 格式/图标.svg": ("assets/lumaview.svg", "512x512"),
    "05 色彩与透明/Display P3.png": ("generated/charts/p3.png", "640x320"),
    "05 色彩与透明/Display P3.jpg": ("generated/charts/p3.jpg", "4096x2048"),
    "05 色彩与透明/半透明.png": ("generated/charts/alpha.png", "4096x512"),
    "06 竖拍/方向 6.tiff": ("generated/portraits/4000x6000.tiff", "4000x6000"),
    "06 竖拍/方向 6.webp": ("generated/portraits/4000x6000.webp", "4000x6000"),
}


def stage_svg(source, work):
    # A Windows checkout may translate LF to CRLF. Normalize only the
    # copy of our own text fixture. Never rewrite a checkout or a raster.
    path = work / "kit.svg"
    if source.is_symlink() or not source.is_file():
        raise ValueError("Expected a regular kit SVG")
    with path.open("xb") as output:
        output.write(source.read_bytes().replace(b"\r\n", b"\n"))
    return path


def pictures(work):
    tools = ROOT / "target/release/examples"
    suffix = ".exe" if platform.system() == "Windows" else ""
    generated = work / "generated"
    generated.mkdir()
    for name, flag in (("photos", "--native"), ("formats", "--formats"),
                       ("png", "--png-4k"), ("portraits", "--portraits")):
        subprocess.run([tools / ("measure" + suffix), generated / name, flag], check=True, timeout=180)
    subprocess.run([tools / ("profile_chart" + suffix), generated / "charts"],
                   check=True, timeout=120, stdout=subprocess.DEVNULL)
    files = {}
    for label, (src, _) in IMAGES.items():
        path = (work if src.startswith("generated/") else ROOT) / src
        files[label] = stage_svg(path, work) if src == "assets/lumaview.svg" else path
    return files


def check_frame(binary, picture, size, work):
    proc = subprocess.run([binary, "--check-window", picture], cwd=work, stdin=subprocess.DEVNULL,
                          capture_output=True, encoding="utf-8", errors="replace", timeout=60)
    frames = re.findall(r"LumaView frame ready \| (\d+x\d+) \|", proc.stdout)
    if size is None:
        if (proc.returncode != 1 or "LumaView frame ready" in proc.stdout
                or "HEIC decoding is not enabled" not in proc.stderr):
            raise ValueError("Unexpected HEIC behavior in a distribution build")
    elif proc.returncode or proc.stdout.count("LumaView frame ready") != 1 or frames != [size]:
        raise ValueError(f"Expected one {size} frame for {picture.name}")


def member(name):
    entry = ZipInfo(f"{FOLDER}/{name}")
    entry.create_system = 3
    entry.external_attr = 0o100644 << 16
    entry.compress_type = ZIP_DEFLATED
    return entry


def package(work, viewer):
    files = pictures(work)
    if any(not path.is_file() or path.is_symlink() for path in files.values()):
        raise ValueError("Expected regular image files")
    checks = {name: digest(path) for name, path in files.items()}
    report = (ROOT / "docs/DEVICE-REPORT.md").read_text(encoding="utf-8")
    docs = {
        "README.md": (ROOT / "docs/DEVICE-KIT.md").read_text(encoding="utf-8"),
        "DEVICE-REPORT.md": report.partition("[English checklist]")[0].rstrip() + "\n",
        "LICENSE": (ROOT / "LICENSE").read_text(encoding="utf-8"),
        "SHA256SUMS.txt": "".join(f"{checks[name]}  {name}\n" for name in sorted(files)),
    }
    archive = work / (FOLDER + ".zip")
    with ZipFile(archive, "x") as output:
        for name, text in docs.items():
            output.writestr(member(name), text.encode("utf-8"))
        for name, path in files.items():
            with path.open("rb") as source, output.open(member(name), "w") as target:
                shutil.copyfileobj(source, target)
    if viewer:
        binary_hash = digest(viewer)
        check_report(subprocess.check_output([viewer, "--build-info"], text=True, timeout=15),
                     platform.system())
    # Read back exactly the known names from the private staging directory.
    # Never use a path supplied by an external archive.
    with ZipFile(archive) as z:
        if z.namelist() != [member(name).filename for name in [*docs, *files]]:
            raise ValueError("Unexpected kit contents")
        # The ZIP may differ across compression libraries. The uncompressed
        # manifest covers the names and hashes of all 22 extracted images.
        for name, text in docs.items():
            data = z.read(member(name).filename)
            if data != text.encode("utf-8"):
                raise ValueError("Incorrect kit documentation")
            print(f"Kit member {name} {hashlib.sha256(data).hexdigest()}")
        for name, (_, size) in IMAGES.items():
            path = work / FOLDER / name
            path.parent.mkdir(parents=True, exist_ok=True)
            with z.open(member(name).filename) as source, path.open("xb") as target:
                shutil.copyfileobj(source, target)
            if digest(path) != checks[name]:
                raise ValueError(f"Invalid sample {name}")
            if viewer:
                check_frame(viewer, path, size, work)
    if any(digest(work / FOLDER / name) != expected for name, expected in checks.items()):
        raise ValueError("An extracted sample was modified")
    if viewer:
        if digest(viewer) != binary_hash:
            raise ValueError("The verified binary changed")
        print(f"Verified 21 picture frames, the disabled HEIC response and 22 hashes on {binary_hash}")
    return archive


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True, help="A new directory")
    parser.add_argument("--viewer", type=Path, help="Optionally exercise a trusted, verified distribution binary")
    args = parser.parse_args()
    if args.output.exists():
        parser.error("Select a fresh output directory")
    viewer = args.viewer.resolve(strict=True) if args.viewer else None
    with tempfile.TemporaryDirectory(prefix="lumaview-kit-") as tmp:
        archive = package(Path(tmp), viewer)
        expected = digest(archive)
        args.output.mkdir(parents=True)
        destination = args.output / archive.name
        with archive.open("rb") as source, destination.open("xb") as target:
            shutil.copyfileobj(source, target)
        if digest(destination) != expected:
            raise ValueError("Device kit copy failed verification")
        line = f"{expected}  {archive.name}\n"
        with destination.with_suffix(".zip.sha256").open("x", encoding="ascii", newline="\n") as output:
            output.write(line)
        print(line, end="")


if __name__ == "__main__":
    run_local(main)
