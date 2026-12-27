#!/usr/bin/env python3
"""Compare trusted Linux builds on one disposable X11 desktop, in balanced order.

Uses the same launch and pixel tests as bench_cold_x11 and bench_large_x11.
Give the two executables and independently verified SHA-256 digests. Use the
generated JPEG fixtures from examples/measure. The report omits local paths.
"""
import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import re
import shutil
import statistics
import subprocess
import sys
import tempfile

from tool_env import run_local


def digest(path):
    result = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            result.update(chunk)
    return result.hexdigest()


def check_programs(programs, expected):
    for label, binary in programs.items():
        if not re.fullmatch("[a-f0-9]{64}", expected[label]) or digest(binary) != expected[label]:
            raise ValueError(f"Unexpected executable digest for {label}")


def album_digest(folder):
    images = list(folder.glob("photo*.jpg"))
    paths = [folder / f"photo{i}.jpg" for i in range(len(images))]
    if not 4 <= len(images) <= 10000 or len(images) % 2 or set(paths) != set(folder.iterdir()):
        raise ValueError("Use an unmodified, even-sized measure JPEG gallery")
    result = hashlib.sha256()
    for path in paths:
        if path.is_symlink() or not path.is_file():
            raise ValueError("Expected regular files")
        result.update(bytes.fromhex(digest(path)))
    return result.hexdigest()


def order(blocks):
    # Reverse which build goes first in each group of four.
    return [label for index in range(blocks) for label in ("ABBA" if index % 2 == 0 else "BAAB")]


def stats(values):
    data = sorted(values)
    if not data or any(not math.isfinite(x) or x < 0 for x in data):
        raise ValueError("Invalid measurement")
    return {"n": len(data), "median": statistics.median(data),
            "p95": data[math.ceil(len(data) * .95) - 1], "maximum": data[-1]}


def launch(record, runs):
    modes = {"cold_files_empty_shaders", "cold_files_reused_shaders", "reused_files_and_shaders"}
    if set(record["samples"]) != modes:
        raise ValueError("Missing launch measurements")
    for group, entries in record["samples"].items():
        if len(entries) != runs:
            raise ValueError("Incomplete launch measurements")
        for sample in entries:
            if not 0 < sample["map_ms"] <= sample["first_pixels_ms"]:
                raise ValueError("Invalid launch clock boundaries")
            for key in ("binary", "jpeg"):
                pages, total = sample["resident_and_total_pages"][key]
                if not 0 <= pages <= total or total == 0 or (pages > 0) != group.startswith("reused"):
                    raise ValueError("Unexpected page residency")


def browse(record, steps, scale):
    sizes = [round(scale * edge) for edge in (980, 680)]
    if record["window_pixels"] != sizes or record["cache_mib"] != 64 or not record["prefetch"]:
        raise ValueError("Window or settings differ from the requested test")
    if (record["next_ms"]["n"] != steps or len(record["next_ms"]["samples"]) != steps
            or len(record["damage_events"]) != steps or min(record["damage_events"]) < 1):
        raise ValueError("Missing navigation or visible damage")
    if record["final_file"] != f"photo{(steps + 1 - 7) % record['files']}.jpg":
        raise ValueError("Unexpected selection after reverse navigation")


def summarize(mode, records):
    if mode == "cold":
        return {key: stats(item["first_pixels_ms"] for run in records for item in run["samples"][key])
                for key in records[0]["samples"]}
    return {
        "switch_ms": stats(t for run in records for t in run["next_ms"]["samples"]),
        "navigation_cpu_s": stats(run["navigation_cpu_s"] for run in records),
        "peak_mib": stats(run["after_reverse_burst_mib"]["VmHWM"] for run in records),
        "pause_mib": stats(run["pause"]["after_mib"]["VmRSS"] for run in records),
        "resume_ms": stats(run["pause"]["resume_ms"] for run in records),
    }


def compare(args):
    programs = {"A": args.baseline.resolve(strict=True), "B": args.candidate.resolve(strict=True)}
    expected = {"A": args.baseline_sha256, "B": args.candidate_sha256}
    check_programs(programs, expected)
    if expected["A"] == expected["B"]:
        raise ValueError("Supply different builds")
    fixtures = args.fixtures.resolve(strict=True)
    fingerprint = album_digest(fixtures / "browse")
    count = len(list((fixtures / "browse").iterdir()))
    child_env = {**os.environ, "GPUI_X11_SCALE_FACTOR": str(args.scale)}
    child_env.pop("WAYLAND_DISPLAY", None)
    sequence = order(args.blocks)
    records = []
    cold = args.mode == "cold"
    helper = Path(__file__).with_name("bench_cold_x11.py" if cold else "bench_large_x11.py")
    flags = (["--runs", str(args.runs)] if cold else
             ["--steps", str(args.steps), "--dwell", str(args.dwell), "--rest", "5", "--damage"])
    for i, label in enumerate(sequence, 1):
        check_programs(programs, expected)
        print(f"{args.mode} trial {i}/{len(sequence)} {label}", file=sys.stderr, flush=True)
        with tempfile.TemporaryDirectory(prefix="lumaview-pair-") as work:
            root = Path(work)
            env = {**child_env, "XDG_CACHE_HOME": str(root / "cache"),
                   "XDG_STATE_HOME": str(root / "state"), "MESA_SHADER_CACHE_DIR": str(root / "mesa")}
            cmd = [sys.executable, helper, "--binary", programs[label], "--fixtures", fixtures, *flags]
            record = json.loads(subprocess.check_output(cmd, env=env, timeout=900))
        if cold:
            launch(record, args.runs)
        else:
            if record["files"] != count:
                raise ValueError("Album size changed")
            browse(record, args.steps, args.scale)
        records.append(record)
    check_programs(programs, expected)
    if album_digest(fixtures / "browse") != fingerprint:
        raise ValueError("Image files changed during measurement")
    summary = {key: summarize(args.mode, [r for k, r in zip(sequence, records) if k == key])
               for key in programs}
    return dict(mode=args.mode, scale=args.scale, program_sha256=expected,
                ordered_input_sha256=fingerprint, order=sequence, summary=summary, trials=records)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("baseline", "candidate"):
        parser.add_argument("--" + name, type=Path, required=True)
        parser.add_argument("--" + name + "-sha256", required=True)
    parser.add_argument("--fixtures", type=Path, required=True)
    parser.add_argument("--mode", choices=("cold", "browse"), required=True)
    parser.add_argument("--scale", type=int, choices=(1, 2), default=1)
    parser.add_argument("--blocks", type=int, default=2, help="Groups of 4 runs (ABBA, BAAB)")
    parser.add_argument("--runs", type=int, default=5, help="Cold starts per condition and trial")
    parser.add_argument("--steps", type=int, default=96, help="Photo changes per browsing trial")
    parser.add_argument("--dwell", type=float, default=.1, help="Seconds after each visible photo")
    args = parser.parse_args()
    if not 1 <= args.blocks <= 8 or not 1 <= args.runs <= 50 or not 1 <= args.steps <= 1000:
        parser.error("Use 1–8 blocks, 1–50 launches and 1–1000 steps")
    if args.mode == "cold" and args.scale != 1:
        parser.error("The cold test measures first pixels at 1x")
    if not 0 <= args.dwell <= 5 or args.dwell * args.steps > 600:
        parser.error("Keep total dwell below 600 seconds and each dwell at most 5 seconds")
    if args.mode == "cold" and not shutil.which("vmtouch"):
        parser.error("Cold trials require vmtouch")
    print(json.dumps(compare(args), allow_nan=False))


if __name__ == "__main__":
    run_local(main)
