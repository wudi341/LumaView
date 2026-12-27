#!/usr/bin/env python3
"""Measure rendered navigation, lifetime peak and settled idle cost of a release package."""
import argparse
import ctypes as ct
import hashlib
import json
import math
import os
from pathlib import Path
import platform
import re
from statistics import median
import subprocess
import tempfile
import time

from bench_native import ROOT, OS, posix_peak, windows_peak

STEP = re.compile(r"LumaView step (\d+) \| (\d+x\d+) \| ([\d.]+) ms")
DEVICE = re.compile(r"LumaView device \| (\d+) \| (\d+x\d+) \| ([\d.]+) \| (.*)")


def usage(process, working):
    """Sample the child only. CPU seconds are user + kernel, not wall time."""
    if OS == "Windows":
        from ctypes import wintypes as w
        times = ct.WinDLL("kernel32", use_last_error=True).GetProcessTimes
        times.argtypes = [w.HANDLE] + [ct.POINTER(w.FILETIME)] * 4
        times.restype = w.BOOL
        values = [w.FILETIME() for _ in range(4)]
        if not times(process, *(ct.byref(v) for v in values)):
            raise ct.WinError(ct.get_last_error())
        cpu = sum((v.dwHighDateTime << 32) + v.dwLowDateTime for v in values[2:]) / 1e7
        return cpu, working
    if OS == "Darwin":
        rss, cpu = subprocess.check_output(
            ["/bin/ps", "-p", str(process), "-o", "rss=", "-o", "time="],
            text=True, env={**os.environ, "LC_ALL": "C"}, timeout=3).split()
        seconds = 0.
        for number in cpu.split(":"):
            seconds = seconds * 60 + float(number)
        return seconds, int(rss) * 1024
    stat = Path(f"/proc/{process}/stat").read_text().rsplit(")", 1)[1].split()
    cpu = (int(stat[11]) + int(stat[12])) / os.sysconf("SC_CLK_TCK")
    return cpu, int(stat[21]) * os.sysconf("SC_PAGE_SIZE")


def scene_size(index):
    if index % 1000 == 0:
        return "8192x5462"
    if index % 250 == 0:
        return "3840x2160"
    if index % 25 == 0:
        return "1920x1080"
    return "640x400"


def measure(binary, root, album, delay, numbered=False):
    log = root / "viewer.log"
    idle = []
    progress = []
    last_poll = 0.

    def sample(process, working):
        nonlocal last_poll
        now = time.monotonic()
        if len(idle) == 2 or now - last_poll < .05:
            return
        last_poll = now
        if not idle:
            content = log.read_bytes()
            if numbered:
                count = content.count(b"LumaView step ")
                if count >= (len(progress) + 1) * 100:
                    cpu, rss = usage(process, working)
                    progress.append(dict(steps=count, cpu_seconds=round(cpu, 3),
                                         resident_mib=round(rss / 2**20, 2)))
            if b"LumaView idle start" not in content:
                return
        elif now - idle[0][0] < 5:
            return
        cpu, rss = usage(process, working)
        idle.append((time.monotonic(), cpu, rss))

    with log.open("wb") as output:
        proc = subprocess.Popen([binary, "--check-gallery", str(delay), album],
                                cwd=root, stdin=subprocess.DEVNULL, stdout=output, stderr=output)
        try:
            observe = windows_peak if OS == "Windows" else posix_peak
            peak = observe(proc, observer=sample, timeout=315)
        finally:
            if proc.returncode is None:
                proc.kill()
                proc.wait(timeout=10)
    text = log.read_text(encoding="utf-8", errors="replace")
    display = DEVICE.search(text)
    steps = STEP.findall(text)
    count = len(list(album.glob("*.jpg")))

    def expected(step):
        return scene_size(step % count) if numbered else album.name

    if (proc.returncode or not display or len(idle) != 2 or "LumaView idle end" not in text
            or f"LumaView gallery | {count} | {delay} ms" not in text
            or len(steps) != count or any(int(n) != i or size != expected(i)
                                          for i, (n, size, _) in enumerate(steps, 1))):
        raise RuntimeError(f"Invalid gallery run ({proc.returncode}): {text[-2000:]}")
    samples = [float(value) for _, _, value in steps]
    seconds = idle[1][0] - idle[0][0]
    percent = 100 * (idle[1][1] - idle[0][1]) / seconds
    result = dict(files=count, dwell_ms=delay, logical_processors=int(display[1]),
                  viewport_pixels=display[2], dpi_scale=float(display[3]), device=display[4].strip(),
                  median_ms=round(median(samples), 3),
                  p95_ms=sorted(samples)[math.ceil(len(samples) * .95) - 1],
                  peak_mib=round(peak / 2**20, 2), idle_mib=round(idle[1][2] / 2**20, 2),
                  idle_seconds=round(seconds, 3), idle_one_core_pct=round(percent, 3))
    print(f"Gallery {album.name} {result}", flush=True)
    if numbered:
        if not progress or progress[-1]["steps"] != count:
            raise RuntimeError(f"Incomplete library sampling: {progress}")
        result["progress"] = progress
    return dict(**result, samples_ms=samples)


def library(binary, root):
    generator = ROOT / "target/release/examples" / ("measure.exe" if OS == "Windows" else "measure")
    corpus = root / "catalog"
    scan = json.loads(subprocess.check_output([generator, corpus], timeout=300))
    samples = scan["scan_us"]
    if len(samples) != 11 or len(list((corpus / "scan").glob("image*.jpg"))) != 10000:
        raise RuntimeError("Incomplete directory scan")
    print(f"10000 file scans, median {median(samples) / 1000:.3f} ms", flush=True)
    album = root / "numbered"
    subprocess.run([generator, album, "--endurance", "1000"], timeout=300, check=True)

    def manifest():
        return {p.name: hashlib.sha256(p.read_bytes()).digest() for p in album.iterdir()}

    before = manifest()
    if set(before) != {f"scene{i}.jpg" for i in range(1000)}:
        raise RuntimeError("Missing test images")
    run = measure(binary, root, album, 0, numbered=True)
    if before != manifest():
        raise RuntimeError("The test album changed during navigation")
    print("Verified 1000 numbered images and original file hashes.", flush=True)
    return dict(scan_us=samples, verified_inputs=len(before), navigation=run)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--fixtures", type=Path, help="Use galleries made by measure --galleries")
    mode.add_argument("--library", action="store_true", help="Measure 10k scans and 1000 mixed images")
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    result = dict(system=OS, machine=platform.machine(), revision=os.environ.get("GITHUB_SHA"),
                  sha256=hashlib.sha256(binary.read_bytes()).hexdigest())
    with tempfile.TemporaryDirectory(prefix="lumaview-profile-") as tmp:
        root = Path(tmp)
        if args.library:
            result.update(library(binary, root))
        elif args.fixtures:
            photos = args.fixtures.resolve(strict=True)
        else:
            photos = root / "photos"
            suffix = ".exe" if OS == "Windows" else ""
            generator = ROOT / f"target/release/examples/measure{suffix}"
            subprocess.run([generator, photos, "--galleries"], timeout=300, check=True)
        if not args.library:
            result["galleries"] = {}
            for size in ("1920x1080", "3840x2160", "8192x5462"):
                for dwell in ([100, 450] if size == "8192x5462" else [100]):
                    result["galleries"][f"{size}-{dwell}"] = measure(binary, root, photos / size, dwell)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
