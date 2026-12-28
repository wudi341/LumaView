#!/usr/bin/env python3
"""Validate the recorded 2× Linux lap and write its two plots as SVG to stdout."""
import json
from math import ceil
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(ROOT / "scripts"))
from bench_pair_x11 import numbered, stats
from tool_env import run_local


def read_lap():
    folder = Path(__file__).resolve().parent
    document = json.loads((folder / "linux-x86_64/reverse-2x.json").read_text(encoding="utf-8"))
    info = json.loads((folder.parent / "2e3b820/linux-x86_64/contents.json").read_text(encoding="utf-8"))
    if document["sha256"] != info["files_sha256"]["bin/lumaview"]:
        raise ValueError("Wrong viewer digest")
    numbered(document, 10000, 2, True)
    samples = document["blocks"]
    if len(samples) != 40:
        raise ValueError("Expected 40 blocks")
    for n, block in enumerate(samples):
        times = document["step_timing"][250*n:250*(n+1)]
        measures = stats(row[-1] for row in times)
        if block["step"] != (n + 1) * 250 or any(block[key] != value for key, value in measures.items()):
            raise ValueError("Inconsistent block timings")
        if not 0 < block["VmRSS"] <= block["VmHWM"]:
            raise ValueError("Inconsistent memory counters")
    return samples


def main():
    samples = read_lap()
    lines = [
        '<svg xmlns="http://www.w3.org/2000/svg" width="1120" height="620" viewBox="0 0 1120 620" '
        'role="img" aria-labelledby="title desc">',
        '<title id="title">10,000 JPEGs in reverse order / 万图反向浏览</title>',
        '<desc id="desc">Memory at 250-image intervals. Median and P95 key-to-window latencies '
        'in disjoint blocks of 250 consecutive steps. Both axes start at zero.</desc>',
        '<rect width="1120" height="620" fill="#fafbfc"/>',
        '<g font-family="Inter, DejaVu Sans, Noto Sans CJK SC, sans-serif" fill="#152e39">',
    ]

    def text(x, y, label, size=15, weight=400, anchor="start"):
        lines.append(f'<text x="{x}" y="{y}" font-size="{size}" font-weight="{weight}" '
                     f'text-anchor="{anchor}">{label}</text>')

    def trace(path, color, width=1):
        lines.append(f'<path d="{path}" fill="none" stroke="{color}" stroke-width="{width}" '
                     'stroke-linejoin="round"/>')

    def x(step):
        return 86 + 990 * step / 10000

    def chart(y, label, spec):
        text(32, y, label, 19, 700)
        step = max(1, ceil(max(p[key] for p in samples for key, _, _ in spec) / 40)) * 10
        for k in range(5):
            t = y + 188 - 40 * k
            text(69, t + 5, str(k * step), 15, anchor="end")
            trace(f"M86 {t}h990", "#cbd5dc")
        for n, (key, name, color) in enumerate(spec):
            px = 588 + 254 * n
            trace(f"M{px} {y - 5}h21", color, 4)
            text(px + 31, y, name, 16, 600)
            points = [(x(p["step"]), y + 188 - 40 * p[key] / step) for p in samples]
            trace("M" + " L".join(f"{a:.2f} {b:.2f}" for a, b in points), color, 2.5)
            for a, b in points:
                lines.append(f'<circle cx="{a:.2f}" cy="{b:.2f}" r="2.6" fill="{color}"/>')
        for index in range(0, 10001, 2000):
            text(x(index), y + 211, f"{index:,}", anchor="middle")

    text(32, 44, "10,000 JPEGs in reverse order  /  万图反向浏览", 27, 700)
    text(32, 75, "2e3b820   ·   Linux X11   ·   llvmpipe   ·   1960 × 1360   ·   2×   ·   25 ms dwell   /   额外停留 25 毫秒", 16)
    chart(119, "Memory / 进程内存   MiB", [("VmRSS", "RSS / 驻留内存", "#027968"),
                                       ("VmHWM", "Peak / 历史峰值", "#535ca3")])
    chart(369, "Key to matching pixels / 切图耗时   ms", [("median", "Median / 中位", "#027968"),
                                                       ("p95", "P95 / 第 95 百分位", "#b84914")])
    text(86, 609, "Steps   ·   One point per 250 images   /   横轴为累计切图次数，每 250 张一个点", 15)
    lines.append("</g></svg>")
    sys.stdout.buffer.write(("\n".join(lines) + "\n").encode("utf-8"))


if __name__ == "__main__":
    run_local(main)
