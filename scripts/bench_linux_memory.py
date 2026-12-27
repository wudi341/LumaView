"""Linux memory counters for one viewer child. Keep no paths or addresses."""
import os
from pathlib import Path
import re

COUNTER = re.compile(r"^(VmRSS|VmHWM|VmSwap|RssAnon|RssFile|RssShmem):\s+(\d+) kB$", re.M)
HEADER = re.compile(r"^[0-9a-fA-F]+-[0-9a-fA-F]+\s")


def mapping_totals(lines):
    """Only collect RSS for [heap] and unlabeled mappings.

    Both groups may overlap the kernel's RssAnon count. Never add them
    to that number or interpret them as the application's image cache.
    """
    totals = {"heap_rss_kib": 0, "unnamed_rss_kib": 0, "unnamed_at_least_1_mib": 0}
    group = None
    seen = False
    for line in lines:
        if HEADER.match(line):
            fields = line.split(maxsplit=5)
            group = None
            if len(fields) == 5:
                group = "unnamed_rss_kib"
            elif len(fields) == 6 and fields[5].strip() == "[heap]":
                group = "heap_rss_kib"
        elif line.startswith("Rss:") and group:
            match = re.fullmatch(r"Rss:\s+(\d+) kB\s*", line)
            if not match:
                return None
            rss = int(match[1])
            totals[group] += rss
            if group == "unnamed_rss_kib" and rss >= 1024:
                totals["unnamed_at_least_1_mib"] += 1
            seen = True
            group = None
    return totals if seen else None


def child_counters(status, parent):
    match = re.search(r"^PPid:\s+(\d+)$", status, re.M)
    if not match or int(match[1]) != parent:
        raise RuntimeError("Expected a direct child of the benchmark")
    return {key: int(value) for key, value in COUNTER.findall(status)}


def sample(pid):
    proc = Path("/proc") / str(pid)
    counters = child_counters((proc / "status").read_text(errors="replace"), os.getpid())
    try:
        with (proc / "smaps").open(errors="replace") as lines:
            selected = mapping_totals(lines)
    except (PermissionError, FileNotFoundError):
        selected = None
    return {"status_kib": counters, "selected_smaps": selected}
