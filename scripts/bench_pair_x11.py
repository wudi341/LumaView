#!/usr/bin/env python3
"""Compare trusted Linux builds on one disposable X11 desktop, in balanced order.

Uses the same launch and pixel tests as bench_cold_x11, bench_large_x11 and endurance_x11.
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

from bench_gallery_native import numbered_digest, numbered_hashes, timing_by_resolution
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


def launch(record, runs, image_format="jpeg"):
    modes = {"cold_files_empty_shaders", "cold_files_reused_shaders", "reused_files_and_shaders"}
    if record.get("image_format", "jpeg") != image_format or set(record["samples"]) != modes:
        raise ValueError("Missing launch measurements")
    for group, entries in record["samples"].items():
        if len(entries) != runs:
            raise ValueError("Incomplete launch measurements")
        for sample in entries:
            if not 0 < sample["map_ms"] <= sample["first_pixels_ms"]:
                raise ValueError("Invalid launch clock boundaries")
            for key in ("binary", image_format):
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


def numbered(record, steps, scale, reverse):
    """Check every title and pixel boundary before pooling complete laps."""
    count = record["files"]
    if (not 2 <= count <= 10000 or steps % count or record["verified_jpeg_hashes"] != count
            or record["window_pixels"] != [980 * scale, 680 * scale]
            or record["reverse"] != reverse or not record["prefetch"]):
        raise ValueError("Expected complete numbered laps at the requested scale and direction")
    if (record["timing_fields"] != ["step", "index", "key_sent_ms", "title_ms", "pixels_ms"]
            or len(record["step_timing"]) != steps):
        raise ValueError("Incomplete display samples")
    samples = []
    for i, (step, index, sent, title, pixels) in enumerate(record["step_timing"], 1):
        if (step != i or index != (-i if reverse else i) % count
                or not 0 <= sent <= title <= pixels):
            raise ValueError("Invalid image order or timing")
        samples.append(pixels)
    if (record["timing_ms"] != stats(samples)
            or record["by_resolution"] != timing_by_resolution(samples, count, reverse=reverse)):
        raise ValueError("Timing summaries do not match the numbered samples")
    if min(record["idle"]["panel_events"], record["idle"]["next_events"]) < 1:
        raise ValueError("Missing XDamage positive controls")


def summarize(mode, records):
    if mode == "cold":
        result = {}
        for key in records[0]["samples"]:
            rows = [item for run in records for item in run["samples"][key]]
            result[key] = stats(item["first_pixels_ms"] for item in rows)
            result[key]["peak_to_first_pixels_mib"] = stats(item["peak_to_first_pixels_mib"] for item in rows)
        return result
    if mode == "numbered":
        samples = [step[4] for run in records for step in run["step_timing"]]
        return {
            "switch_ms": stats(samples),
            "by_resolution": timing_by_resolution(samples, records[0]["files"], reverse=records[0]["reverse"]),
            "cpu_ms_per_step": 1000 * sum(r["cpu_s"] for r in records) / len(samples),
            "peak_mib": stats(r["idle"]["after"]["VmHWM"] for r in records),
            "idle_mib": stats(r["idle"]["after"]["VmRSS"] for r in records),
        }
    return {
        "switch_ms": stats(t for run in records for t in run["next_ms"]["samples"]),
        "navigation_cpu_s": stats(run["navigation_cpu_s"] for run in records),
        "peak_mib": stats(run["after_reverse_burst_mib"]["VmHWM"] for run in records),
        "pause_mib": stats(run["pause"]["after_mib"]["VmRSS"] for run in records),
        "resume_ms": stats(run["pause"]["resume_ms"] for run in records),
    }


def cold_fixture(root, portrait, chart):
    if portrait:
        return root / f"4000x6000.{portrait}"
    if chart:
        return root / f"large.{chart}"
    return None


def compare(args):
    programs = {"A": args.baseline.resolve(strict=True), "B": args.candidate.resolve(strict=True)}
    expected = {"A": args.baseline_sha256, "B": args.candidate_sha256}
    check_programs(programs, expected)
    if expected["A"] == expected["B"]:
        raise ValueError("Supply different builds")
    fixtures = args.fixtures.resolve(strict=True)
    scenes = args.mode == "numbered"
    still = cold_fixture(fixtures, args.portrait, args.chart)
    if scenes:
        inputs = numbered_hashes(fixtures)
        fingerprint = numbered_digest(inputs)
        count = len(inputs)
        if args.steps % count:
            raise ValueError("Numbered trials require a whole number of laps")
    elif still:
        if still.is_symlink() or not still.is_file():
            raise ValueError("Expected a regular image from the selected measure mode")
        fingerprint = digest(still)
    else:
        fingerprint = album_digest(fixtures / "browse")
        count = len(list((fixtures / "browse").iterdir()))
    child_env = {**os.environ, "GPUI_X11_SCALE_FACTOR": str(args.scale)}
    child_env.pop("WAYLAND_DISPLAY", None)
    sequence = order(args.blocks)
    records = []
    helpers = {"cold": "bench_cold_x11.py", "browse": "bench_large_x11.py", "numbered": "endurance_x11.py"}
    helper = Path(__file__).with_name(helpers[args.mode])
    flags = ["--album" if scenes else "--fixtures", fixtures]
    if args.mode == "cold":
        flags.extend(["--runs", str(args.runs)])
        if args.portrait:
            flags.extend(["--portrait", args.portrait])
        if args.chart:
            flags.extend(["--chart", args.chart])
    else:
        flags.extend(["--steps", str(args.steps), "--dwell", str(args.dwell)])
        if scenes:
            flags.extend(["--step-timing", "--memory-map", "--scale", str(args.scale), "--idle", "8"])
            if args.reverse:
                flags.append("--reverse")
        else:
            flags.extend(["--rest", "5", "--damage"])
    for i, label in enumerate(sequence, 1):
        check_programs(programs, expected)
        print(f"{args.mode} trial {i}/{len(sequence)} {label}", file=sys.stderr, flush=True)
        with tempfile.TemporaryDirectory(prefix="lumaview-pair-") as work:
            root = Path(work)
            env = {**child_env, "XDG_CACHE_HOME": str(root / "cache"),
                   "XDG_STATE_HOME": str(root / "state"), "MESA_SHADER_CACHE_DIR": str(root / "mesa")}
            cmd = [sys.executable, helper, "--binary", programs[label], *flags]
            record = json.loads(subprocess.check_output(cmd, env=env, timeout=900))
        if args.mode == "cold":
            launch(record, args.runs, args.portrait or args.chart or "jpeg")
        elif scenes:
            if (record["sha256"] != expected[label] or record["files"] != count
                    or record["ordered_jpeg_digests_sha256"] != fingerprint
                    or record["dwell_s"] != args.dwell):
                raise ValueError("Unexpected program, input gallery or dwell")
            numbered(record, args.steps, args.scale, args.reverse)
        else:
            if record["files"] != count:
                raise ValueError("Album size changed")
            browse(record, args.steps, args.scale)
        records.append(record)
    check_programs(programs, expected)
    if scenes:
        current = numbered_digest(numbered_hashes(fixtures))
    else:
        current = digest(still) if still else album_digest(fixtures / "browse")
    if current != fingerprint:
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
    parser.add_argument("--mode", choices=("cold", "browse", "numbered"), required=True)
    parser.add_argument("--reverse", action="store_true", help="Run numbered laps backwards")
    image = parser.add_mutually_exclusive_group()
    image.add_argument("--portrait", choices=("tiff", "webp"), help="Use a 24 MP portrait for cold starts")
    image.add_argument("--chart", choices=("png", "tiff"), help="Use a landscape chart from measure")
    parser.add_argument("--scale", type=int, choices=(1, 2), default=1)
    parser.add_argument("--blocks", type=int, default=2, help="Groups of 4 runs (ABBA, BAAB)")
    parser.add_argument("--runs", type=int, default=5, help="Cold starts per condition and trial")
    parser.add_argument("--steps", type=int, default=96, help="Photo changes per trial. Use complete laps for numbered images.")
    parser.add_argument("--dwell", type=float, default=.1, help="Seconds after each visible photo")
    args = parser.parse_args()
    limit = 10000 if args.mode == "numbered" else 1000
    if not 1 <= args.blocks <= 8 or not 1 <= args.runs <= 50 or not 1 <= args.steps <= limit:
        parser.error(f"Use 1–8 blocks, 1–50 launches and 1–{limit} steps")
    if args.reverse and args.mode != "numbered":
        parser.error("Reverse navigation requires numbered images")
    if (args.portrait or args.chart) and args.mode != "cold":
        parser.error("Portrait and chart measurements require cold mode")
    if args.mode == "cold" and args.scale != 1:
        parser.error("The cold test measures first pixels at 1x")
    if not 0 <= args.dwell <= 5 or args.dwell * args.steps > 600:
        parser.error("Keep total dwell below 600 seconds and each dwell at most 5 seconds")
    if args.mode == "cold" and not shutil.which("vmtouch"):
        parser.error("Cold trials require vmtouch")
    print(json.dumps(compare(args), allow_nan=False))


if __name__ == "__main__":
    run_local(main)
