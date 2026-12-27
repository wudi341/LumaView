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
RETAINED = re.compile(r"LumaView retained \| (\d+) \| (\d+) \| (\d+) \| (\d+) \| (\d+)")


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


def scene_dimensions(index):
    if index % 1000 == 0:
        return 8192, 5462
    if index % 250 == 0:
        return 3840, 2160
    if index % 25 == 0:
        return 1920, 1080
    return 640, 400


def scene_size(index):
    width, height = scene_dimensions(index)
    return f"{width}x{height}"


def timing_by_resolution(samples, files, *, reverse=False):
    """Group numbered steps after the initial frame. The wrap back to scene0 is timed."""
    if not 2 <= files <= 10_000 or not samples:
        raise ValueError("Expected a numbered gallery and at least one step")
    groups = {}
    for step, elapsed in enumerate(samples, 1):
        if not math.isfinite(elapsed) or elapsed < 0:
            raise ValueError("Invalid step latency")
        index = (-step if reverse else step) % files
        groups.setdefault(scene_size(index), []).append(elapsed)
    result = {}
    for size, times in groups.items():
        times.sort()
        result[size] = dict(n=len(times), median_ms=median(times),
                            p95_ms=times[math.ceil(len(times) * .95) - 1],
                            maximum_ms=times[-1])
    return result


def numbered_hashes(album):
    """Verify the exact generated gallery before timing and again after exit."""
    paths = list(album.iterdir())
    if not 2 <= len(paths) <= 10_000 or {p.name for p in paths} != {
            f"scene{i}.jpg" for i in range(len(paths))}:
        raise ValueError("Use a fresh directory from measure --endurance")
    digests = {}
    for path in paths:
        if path.is_symlink() or not path.is_file():
            raise ValueError("Expected regular JPEG fixtures")
        digest = hashlib.sha256()
        with path.open("rb") as source:
            for block in iter(lambda: source.read(256 * 1024), b""):
                digest.update(block)
        digests[path.name] = digest.digest()
    return digests


def numbered_digest(digests):
    """SHA-256 of binary file digests ordered by the generated filename."""
    return hashlib.sha256(b"".join(digests[k] for k in sorted(digests))).hexdigest()


def verify_markers(text, count, native):
    """Check complete sequences, including the first image after wrapping."""
    order = [*range(count), 0]
    native_order = [n for n in order if n % 25 < 2] if native else []
    for label, expected in (("texture", order), ("native", native_order)):
        seen = [int(n) for n in re.findall(rf"Verified {label} scene (\d+)", text)]
        if seen != expected:
            raise RuntimeError(f"Incorrect {label} readbacks: {len(seen)} of {len(expected)}")
    return {"texture_checks": len(order), "native_checks": len(native_order)}


def retained_memory(text, count):
    # Cache bytes and live base buffers overlap. Never add them together.
    rows = []
    for fields in RETAINED.findall(text):
        step, cached, limit, images, live = map(int, fields)
        if cached > limit or not (limit and images and live):
            raise RuntimeError("Invalid image memory counters")
        rows.append(dict(step=step, cache_bytes=cached, budget_bytes=limit,
                         live_images=images, live_photo_bytes=live))
    if [r["step"] for r in rows] != [*range(100, count + 1, 100), 0]:
        raise RuntimeError("Incomplete image memory observations")
    idle = rows.pop()
    del idle["step"]
    return {"image_memory": rows, "image_memory_after_idle": idle}


def measure(binary, root, album, delay, numbered=False, endurance=False, textures_only=False):
    log = root / "viewer.log"
    idle = []
    progress = []
    last_poll = 0.
    offset = completed = 0
    env = os.environ.copy()
    env.pop("LUMAVIEW_TEST_ENDURANCE", None)
    if endurance:
        env["LUMAVIEW_TEST_ENDURANCE"] = "textures-only" if textures_only else "1"

    def sample(process, working):
        nonlocal last_poll, offset, completed
        now = time.monotonic()
        if len(idle) == 2 or now - last_poll < .05:
            return
        last_poll = now
        if not idle:
            # Read new, complete lines only. Avoid rescanning the entire
            # trace on every poll when a single process visits 10,000 files.
            with log.open("rb") as reader:
                reader.seek(offset)
                data = reader.read()
            content = data[:data.rfind(b"\n") + 1]
            offset += len(content)
            if numbered:
                completed += content.count(b"LumaView step ")
                if completed >= (len(progress) + 1) * 100:
                    cpu, rss = usage(process, working)
                    progress.append(dict(steps=completed, cpu_seconds=round(cpu, 3),
                                         resident_mib=round(rss / 2**20, 2)))
                    if (endurance and OS == "Darwin" and os.getenv("LUMAVIEW_SAMPLE_VMMAP") == "1"
                            and len(progress) in (5, 50, 95)):
                        # Keep the final idle observation free of vmmap work.
                        from bench_macos_memory import sample as memory_sample
                        progress[-1]["vmmap"] = memory_sample(process)
                    if endurance and len(progress) % 10 == 0:
                        print(progress[-1], flush=True)
            if b"LumaView idle start" not in content:
                return
        elif now - idle[0][0] < 5:
            return
        cpu, rss = usage(process, working)
        idle.append((time.monotonic(), cpu, rss))

    with log.open("wb") as output:
        proc = subprocess.Popen([binary, "--check-gallery", str(delay), album],
                                cwd=root, env=env, stdin=subprocess.DEVNULL, stdout=output, stderr=output)
        try:
            observe = windows_peak if OS == "Windows" else posix_peak
            peak = observe(proc, observer=sample, timeout=1820 if endurance else 315)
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
    if numbered:
        result["by_resolution"] = timing_by_resolution(samples, count)
    print(f"Gallery {album.name} {result}", flush=True)
    if endurance:
        native = OS in ("Windows", "Darwin") and not textures_only
        result.update(verify_markers(text, count, native))
        result.update(retained_memory(text, count))
        print("Decoded bytes at last step and after idle:",
              result["image_memory"][-1], result["image_memory_after_idle"], flush=True)
        print(f"Verified {count} numbered textures, wrap and {result['native_checks']} native readbacks.",
              flush=True)
    if numbered:
        if not progress or progress[-1]["steps"] != count:
            raise RuntimeError(f"Incomplete library sampling: {progress}")
        result["progress"] = progress
    return dict(**result, samples_ms=samples)


def library(binary, root, endurance=None, compare_readback=False):
    generator = ROOT / "target/release/examples" / ("measure.exe" if OS == "Windows" else "measure")
    corpus = root / "catalog"
    scan = json.loads(subprocess.check_output([generator, corpus], timeout=300))
    samples = scan["scan_us"]
    if len(samples) != 11 or len(list((corpus / "scan").glob("image*.jpg"))) != 10000:
        raise RuntimeError("Incomplete directory scan")
    print(f"10000 file scans, median {median(samples) / 1000:.3f} ms", flush=True)
    album = root / "numbered"
    count = endurance or 1000
    subprocess.run([generator, album, "--endurance", str(count)], timeout=900, check=True)

    before = numbered_hashes(album)
    if len(before) != count:
        raise RuntimeError("Missing test images")
    if compare_readback:
        # Let the platform initialize its windows and shaders before the
        # four trials. Keep this process out of all reported measurements.
        warmup = subprocess.run([binary, "--check-window", album / "scene0.jpg"],
                                cwd=root, stdin=subprocess.DEVNULL, text=True,
                                capture_output=True, timeout=60)
        if warmup.returncode or f"LumaView frame ready | {scene_size(0)} |" not in warmup.stdout:
            raise RuntimeError("Could not establish the initial scene for the readback study")
        if before != numbered_hashes(album):
            raise RuntimeError("The initial frame check changed the test album")
    # ABBA keeps the mean position of both modes equal. Use a fresh app
    # process for each trial, the same binary and the same set of files.
    order = [False, True, True, False] if compare_readback else [False]
    runs = []
    for index, textures_only in enumerate(order, 1):
        print(f"Trial {index}/{len(order)} textures_only={textures_only}", flush=True)
        run = measure(binary, root, album, 0, numbered=True, endurance=endurance is not None,
                      textures_only=textures_only)
        if before != numbered_hashes(album):
            raise RuntimeError("The test album changed during navigation")
        runs.append(run)
    print(f"Verified {count} numbered images and original file hashes.", flush=True)
    result = dict(scan_us=samples, verified_inputs=len(before), navigation=runs[0],
                  ordered_jpeg_digests_sha256=numbered_digest(before))
    if compare_readback:
        result["additional_trials"] = runs[1:]
        result["same_display_conditions"] = all(
            trial[key] == runs[0][key]
            for trial in runs[1:] for key in ("viewport_pixels", "dpi_scale", "device")
        )
        if not result["same_display_conditions"]:
            print("Display conditions differed. Inspect individual trials before comparing costs.",
                  flush=True)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--fixtures", type=Path, help="Use galleries made by measure --galleries")
    mode.add_argument("--library", action="store_true", help="Measure 10k scans and 1000 mixed images")
    mode.add_argument("--endurance", type=int, help="Exercise the native-session binary on 100 to 10000 numbered photos in batches of 100")
    parser.add_argument("--compare-readback", action="store_true",
                        help="Run four endurance trials with GPU readback on, off, off and on")
    args = parser.parse_args()
    if args.endurance is not None and (not 100 <= args.endurance <= 10000 or args.endurance % 100):
        parser.error("Endurance expects a multiple of 100 from 100 to 10000")
    if args.compare_readback and (not args.endurance or OS not in ("Darwin", "Windows")):
        parser.error("Readback comparison requires --endurance and a supported native GPU test backend")
    binary = args.binary.resolve(strict=True)
    if args.compare_readback:
        report = subprocess.check_output([binary, "--build-info"], text=True, timeout=15)
        if "native-session=true" not in report.splitlines():
            parser.error("The readback control needs the independent native-session binary")
    result = dict(system=OS, machine=platform.machine(), revision=os.environ.get("GITHUB_SHA"),
                  sha256=hashlib.sha256(binary.read_bytes()).hexdigest())
    with tempfile.TemporaryDirectory(prefix="lumaview-profile-") as tmp:
        root = Path(tmp)
        if args.library or args.endurance:
            result.update(library(binary, root, args.endurance, args.compare_readback))
        elif args.fixtures:
            photos = args.fixtures.resolve(strict=True)
        else:
            photos = root / "photos"
            suffix = ".exe" if OS == "Windows" else ""
            generator = ROOT / f"target/release/examples/measure{suffix}"
            subprocess.run([generator, photos, "--galleries"], timeout=300, check=True)
        if not (args.library or args.endurance):
            result["galleries"] = {}
            for size in ("1920x1080", "3840x2160", "8192x5462"):
                for dwell in ([100, 450] if size == "8192x5462" else [100]):
                    result["galleries"][f"{size}-{dwell}"] = measure(binary, root, photos / size, dwell)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    from tool_env import run_local
    run_local(main)
