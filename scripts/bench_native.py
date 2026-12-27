#!/usr/bin/env python3
"""Measure child-local startup and peak process RSS of a packaged native viewer."""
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

ROOT = Path(__file__).resolve().parents[1]
OS = platform.system()
FRAME = re.compile(r"LumaView frame ready \| (\d+x\d+) \| ([0-9.]+) ms \| (.*)")
RASTER = re.compile(r"LumaView initial raster \| (\d+x\d+) \| (\d+x\d+) \| ([0-9.]+)")
STARTUP = re.compile(r"LumaView startup \| ([0-9.]+) \| ([0-9.]+) \| ([0-9.]+) ms")


def startup_times(text, frame_ms):
    """Cumulative boundaries from entry to main. Older builds lack this line."""
    if not math.isfinite(frame_ms) or frame_ms <= 0:
        raise ValueError("Invalid first frame time")
    if "LumaView startup" not in text:
        return None
    events = STARTUP.findall(text)
    if len(events) != 1 or text.count("LumaView startup") != 1:
        raise ValueError("Expected one startup record")
    platform, launch, paint = map(float, events[0])
    if not 0 <= platform <= launch <= paint <= frame_ms:
        raise ValueError("Inconsistent startup times")
    return dict(platform_ms=platform, launch_callback_ms=launch, paint_ms=paint)


def windows_peak(proc, observer=None, timeout=60):
    # Only the child created here. Query its kernel-maintained peak working
    # set while it runs. No elevated permissions or system setting changes.
    from ctypes import wintypes as w

    class Counters(ct.Structure):
        _fields_ = [("size", w.DWORD), ("faults", w.DWORD),
                    ("peak", ct.c_size_t), ("working", ct.c_size_t),
                    ("unused", ct.c_size_t * 6)]

    kernel = ct.WinDLL("kernel32", use_last_error=True)
    kernel.OpenProcess.argtypes = [w.DWORD, w.BOOL, w.DWORD]
    kernel.OpenProcess.restype = w.HANDLE
    kernel.CloseHandle.argtypes = [w.HANDLE]
    query = kernel.K32GetProcessMemoryInfo
    query.argtypes = [w.HANDLE, ct.POINTER(Counters), w.DWORD]
    query.restype = w.BOOL
    handle = kernel.OpenProcess(0x1000, False, proc.pid)  # PROCESS_QUERY_LIMITED_INFORMATION
    if not handle:
        raise ct.WinError(ct.get_last_error())
    try:
        entry = Counters(size=ct.sizeof(Counters))
        peak = 0
        until = time.monotonic() + timeout
        while proc.poll() is None:
            if query(handle, ct.byref(entry), ct.sizeof(entry)):
                peak = max(peak, entry.peak)
                if observer:
                    observer(handle, entry.working)
            if time.monotonic() >= until:
                raise subprocess.TimeoutExpired(proc.args, timeout)
            time.sleep(.003)
        if not peak:
            raise RuntimeError("No peak working set available for the viewer")
        return peak
    finally:
        kernel.CloseHandle(handle)


def posix_peak(proc, observer=None, timeout=60):
    until = time.monotonic() + timeout
    while time.monotonic() < until:
        pid, status, usage = os.wait4(proc.pid, os.WNOHANG)
        if pid:
            proc.returncode = os.waitstatus_to_exitcode(status)
            return usage.ru_maxrss if OS == "Darwin" else usage.ru_maxrss * 1024
        if observer:
            observer(proc.pid, None)
        time.sleep(.003)
    raise subprocess.TimeoutExpired(proc.args, timeout)


def measure(binary, photo, *, legacy=False):
    with tempfile.TemporaryFile() as log:
        begin = time.perf_counter()
        proc = subprocess.Popen([binary, "--check-window", photo], stdout=log, stderr=log,
                                stdin=subprocess.DEVNULL, cwd=ROOT)
        try:
            peak = windows_peak(proc) if OS == "Windows" else posix_peak(proc)
        finally:
            if proc.returncode is None:
                proc.kill()
                proc.wait(timeout=10)
        total = (time.perf_counter() - begin) * 1000
        log.seek(0)
        text = log.read().decode("utf-8", errors="replace")
    event = FRAME.search(text)
    texture = RASTER.search(text)
    if (proc.returncode != 0 or not event or (not texture and not legacy)
            or event[1] != photo.stem or peak <= 0):
        raise RuntimeError(f"Frame or process check failed ({proc.returncode}): {text[-1500:]}")
    result = dict(frame_ms=float(event[2]), process_ms=round(total, 2),
                  peak_mib=round(peak / 2**20, 2), device=event[3].strip())
    times = startup_times(text, result["frame_ms"])
    if times is not None:
        result["startup"] = times
    if texture:
        result.update(initial_texture=texture[1], viewport_pixels=texture[2], scale=float(texture[3]))
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    suffix = ".exe" if OS == "Windows" else ""
    generator = ROOT / f"target/release/examples/measure{suffix}"
    result = dict(system=OS, machine=platform.machine(), sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),
                  revision=os.environ.get("GITHUB_SHA"), samples={})
    with tempfile.TemporaryDirectory(prefix="lumaview-native-profile-") as tmp:
        album = Path(tmp) / "album"
        subprocess.run([generator, album, "--native"], timeout=120, check=True)
        for size, count in (("1920x1080", 5), ("3840x2160", 3), ("8192x5462", 3)):
            samples = [measure(binary, album / f"{size}.jpg") for _ in range(count)]
            result["samples"][size] = samples
            print(f"Packaged {size} JPEG n={count} frame median {median(s['frame_ms'] for s in samples):.1f} ms, "
                  f"peak RSS median {median(s['peak_mib'] for s in samples):.2f} MiB, "
                  f"device {samples[0]['device']}", flush=True)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    from tool_env import run_local
    run_local(main)
