#!/usr/bin/env python3
"""Print the paired TIFF table and regenerate the chart from recorded Linux trials."""
import argparse
from html import escape
import json
from pathlib import Path
from statistics import median
import sys

ROOT = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(ROOT / "scripts"))
from bench_pair_x11 import launch, order, summarize
from tool_env import run_local

HERE = Path(__file__).resolve().parent
TRIALS = HERE / "linux-x86_64" / "tiles"


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def require(value, message):
    if not value:
        raise ValueError(message)


def interop(hashes):
    before = read(TRIALS / "before.json")
    require(before["sha256"] == hashes["packaged"]["A"], "Wrong reference viewer")
    require(len(before["cases"]) == 15, "Unexpected input count")
    require([i for i, row in enumerate(before["cases"], 1) if row.get("probe_exit") == 1]
            == [11, 13, 14], "Different reference failures")
    for name, digests in hashes.items():
        result = read(TRIALS / f"{name}-interop.json")
        require(result["sha256"] == digests["B"], "Wrong candidate viewer")
        require(before["chart_sha256"] == result["chart_sha256"] and
                before["icc_sha256"] == result["icc_sha256"], "Input generator changed")
        for left, right in zip(before["cases"], result["cases"], strict=True):
            require(all(left[key] == right[key] for key in ("case", "sha256", "tags", "expected")),
                    "Different input or reference pixels")
            require([r["scale"] for r in right["runs"]] == [1, 1.25, 2], "Missing display test")
            for r in right["runs"]:
                require(r["fit"] == r["return"], "Different readback after returning to fit")
                require(r["actual"]["line_contrast"] == 205, "Missing one-pixel lines")
                for stage in ("fit", "actual", "return"):
                    pairs = zip(r[stage]["rgb"], right["expected"], strict=True)
                    error = max(abs(v - w) for pixel, expected in pairs
                                for v, w in zip(pixel, expected, strict=True))
                    require(error == r[stage]["largest_error"] <= 1, "Incorrect channel value")


def panning(program):
    data = read(TRIALS / "pan.json")
    require(data["sha256"] == program, "Unexpected program in pan test")
    require([r["scale"] for r in data["runs"]] == [1, 1.5, 2], "Missing scale")
    drags = 0
    for run in data["runs"]:
        require(run["viewport"] == [980 * run["scale"], 680 * run["scale"]], "Wrong window")
        labels = [step["stage"] for step in run["observations"]]
        require(labels == ["EXIF 6", "clockwise", "mirror", "flip"], "Unexpected transforms")
        for index, step in enumerate(run["observations"]):
            width, height = (4096, 2264) if index else (2264, 4096)
            targets = [[width // 2, height // 2], [width - 20, height - 20], [20, 20]]
            require([r["center"] for r in step["regions"]] == targets, "Different crop centers")
            require(all(r["max_error"] == 0 for r in step["regions"]), "A pan sample differs")
            drags += sum(r.get("drags", 0) for r in step["regions"])
    require(drags == 114, "Different number of drags")


def pairs():
    bundled = {key: read(HERE.parent / rev / "linux-x86_64" / "contents.json")
               ["files_sha256"]["bin/lumaview"] for key, rev in (("A", "f8a94c9"), ("B", HERE.name))}
    rasters, programs, files = set(), {}, {}
    for kind in ("local", "packaged"):
        for depth in (8, 16):
            timing = read(TRIALS / f"{kind}-{depth}.json")
            cold = read(TRIALS / f"{kind}-{depth}-cold.json")
            require(timing["bits"] == depth and not timing["prefetch"], "Unexpected gallery")
            require(timing["compression"] == ("None" if depth == 8 else "Zip"), "Wrong codec")
            hashes = programs.setdefault(kind, timing["program_sha256"])
            require(hashes == timing["program_sha256"] == cold["program_sha256"], "Different programs")
            require(kind == "local" or hashes == bundled, "Unexpected CI executable")
            inputs = files.setdefault(depth, timing["input_sha256"])
            require(inputs == timing["input_sha256"], "Input digests differ")
            require(inputs["large.tiff"] == cold["ordered_input_sha256"], "Wrong cold input")
            rasters.add(timing["decoded_rgb8_sha256"])
            require(cold["mode"] == "cold" and cold["scale"] == 1 and cold["order"] == order(2),
                    "Unexpected cold configuration")
            require(len(cold["trials"]) == 8 and hashes["A"] != hashes["B"], "Incomplete comparison")
            for sample in cold["trials"]:
                launch(sample, 3, "tiff")
            summary = {key: summarize("cold", [trial for label, trial in zip(cold["order"], cold["trials"])
                                                if label == key]) for key in "AB"}
            require(summary == cold["summary"], "Different cold statistics")
            for scale in (1, 2):
                warm = timing["warmups"][str(scale)]
                runs = timing["passes"][str(scale)]
                require([r["build"] for r in warm + runs] == ["A", "B", *order(2)], "Unexpected order")
                for row in warm + runs:
                    require(row["scale"] == scale and row["viewport"] == [980 * scale, 680 * scale],
                            "Viewport changed")
                    require(row["actual_mib"]["VmHWM"] >= row["fit_mib"]["VmHWM"] > 0, "Bad peak")
                    require(row["switch_ms"] > 0 and row["return_ms"] > 0, "Bad timing")
                grouped = [[r for r in runs if r["build"] == name] for name in "AB"]

                def med(metric):
                    return tuple(median(map(metric, group)) for group in grouped)

                yield (kind, depth, scale, med(lambda r: r["switch_ms"]),
                       med(lambda r: r["actual_mib"]["VmHWM"]), med(lambda r: r["actual_contrast"]))
    require(len(rasters) == 1, "Different decoded RGB inputs")
    manifest = read(TRIALS / "manifest.json")
    require(programs == manifest["programs"], "Different executable hashes")
    require(rasters == {manifest["rgb8_digest"]}, "Chart digest mismatch")
    require(all(v["large.tiff"] == manifest["images"][str(n)]["sha256"] for n, v in files.items()),
            "Encoded image digests differ from the manifest")
    interop(programs)
    panning(programs["packaged"]["B"])


def cold_rows():
    for name in ("local", "packaged"):
        for depth in (8, 16):
            file = f"{name}-{depth}-cold.json"
            summary = read(TRIALS / file)["summary"]
            cells = [f"[{name} {depth} bit](linux-x86_64/tiles/{file})"]
            for cache in ("cold_files_empty_shaders", "cold_files_reused_shaders", "reused_files_and_shaders"):
                cells.append(" → ".join(f"{summary[k][cache]['median']:.2f}" for k in "AB"))
            for field in ("p95", "peak_to_first_pixels_mib"):
                samples = [summary[k]["cold_files_reused_shaders"][field] for k in "AB"]
                if field == "peak_to_first_pixels_mib":
                    samples = [s["median"] for s in samples]
                cells.append(" → ".join(f"{v:.2f}" for v in samples))
            yield "| " + " | ".join(cells) + " |"


def svg(results):
    # Separate horizontal axes share zero. Values are not normalized per row.
    data = [r for r in results if r[0] == "packaged"]
    out = [
        '<svg xmlns="http://www.w3.org/2000/svg" width="1140" height="586" viewBox="0 0 1140 586" '
        'role="img" aria-labelledby="title desc">',
        '<title id="title">8K TIFF on Linux · Linux 分块 TIFF 实测</title>',
        '<desc id="desc">Median time to the first correct image and peak memory after zoom, '
        'four samples per build and scale. See the accompanying numerical table.</desc>',
        '<rect width="1140" height="586" fill="#fafbfc"/>',
        '<g font-family="Inter, DejaVu Sans, Noto Sans CJK SC, sans-serif" fill="#152e39">',
    ]

    def text(x, y, label, size=16, color="#152e39", weight=400):
        out.append(f'<text x="{x}" y="{y}" font-size="{size}" font-weight="{weight}" '
                   f'fill="{color}">{escape(str(label))}</text>')

    def rect(x, y, width, height, color):
        out.append(f'<rect x="{x}" y="{y}" width="{width:.2f}" height="{height}" fill="{color}"/>')

    colors = ["#71839c", "#027968"]
    text(32, 49, "8K tiled TIFF  /  分块 TIFF", 28, weight=700)
    for i, rev in enumerate(["f8a94c9", HERE.name]):
        start = 800 + 155 * i
        rect(start, 34, 20, 12, colors[i])
        text(start + 30, 47, rev, 17, weight=600)
    text(32, 85, "Linux  ·  X11  ·  llvmpipe  ·  8192 × 5462  ·  4 trials each  /  每组 4 次", 17, "#435e6d")
    text(32, 135, "Input / 图像", 17, weight=700)
    text(224, 135, "Switch / 切图   ms", 17, weight=700)
    text(680, 135, "Peak RSS / 峰值内存   MiB", 17, weight=700)
    peaks = [max(max(row[col]) for row in data) for col in (3, 4)]
    for i, row in enumerate(data):
        y = 152 + 93 * i
        rect(32, y, 1076, 1, "#cbd5dc")
        text(32, y + 39, f"RGB{row[1]}  ·  {row[2]}×", 19, weight=700)
        text(32, y + 65, "Raw / 无压缩" if row[1] == 8 else "Deflate", 15, "#435e6d")
        for col, x in enumerate([224, 680]):
            for group, value in enumerate(row[col + 3]):
                size = 318 * value / peaks[col]
                top = y + 22 + group * 29
                rect(x, top, size, 17, colors[group])
                text(round(x + size) + 9, top + 14, f"{value:.1f}", 16, weight=600)
    rect(32, 524, 1076, 1, "#cbd5dc")
    text(32, 561, "Medians  ·  Peak through 2 s at actual size  /  中位数，内存峰值统计到切换至原始尺寸后 2 秒",
         16, "#435e6d")
    out.extend(["</g>", "</svg>"])
    return "\n".join(out) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--svg", action="store_true", help="Write the SVG to stdout")
    args = parser.parse_args()
    values = list(pairs())
    if args.svg:
        sys.stdout.buffer.write(svg(values).encode("utf-8"))
        return
    for kind, depth, scale, switch, peak, line in values:
        metrics = [" → ".join(f"{v:.2f}" for v in pair) for pair in (switch, peak, line)]
        print(f"| [{kind} {depth} bit](linux-x86_64/tiles/{kind}-{depth}.json) | {scale}× | "
              + " | ".join(metrics) + " |")
    print()
    for row in cold_rows():
        print(row)


if __name__ == "__main__":
    run_local(main)
