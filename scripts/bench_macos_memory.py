"""Aggregate vmmap measurements of the single macOS child under test.

Keep no complete maps, allocation addresses, command lines or paths. These
optional measurements use the runner's normal privileges. A system refusing
inspection does not invalidate the independent native image checks.
"""
import os
import re
import subprocess


SIZE = r"(\d+(?:\.\d+)?)([KMGT]?)"
FOOTPRINT = re.compile(rf"^Physical footprint( \(peak\))?:\s*{SIZE}B?\s*$", re.I)
# Only recognize the resident column when the tool explicitly reports it.
ROW = re.compile(rf"^([A-Za-z_][ A-Za-z_-]*?)\s+{SIZE}\s+{SIZE}(?:\s+|$)")
REGIONS = {
    "MALLOC": "malloc", "IOKit": "io_kit", "IOSurface": "io_surface",
    "IOAccelerator": "io_accelerator", "Metal": "metal", "CG raster data": "cg_raster",
    "Image IO": "image_io", "CoreAnimation": "core_animation", "VM_ALLOCATE": "vm_allocate",
}


def mib(amount, unit):
    return float(amount) * 1024 ** ({"": 0, "K": 1, "M": 2, "G": 3, "T": 4}[unit] - 2)


def totals(text):
    values = {}
    regions = {}
    resident = False
    for line in text.splitlines():
        line = line.strip()
        found = FOOTPRINT.fullmatch(line)
        if found:
            key = "peak_footprint_mib" if found[1] else "footprint_mib"
            values[key] = round(mib(found[2], found[3].upper()), 3)
        if re.search(r"\bVIRTUAL\s+RESIDENT\b", line):
            resident = True
        if not resident:
            continue
        entry = ROW.match(line)
        if entry:
            for prefix, category in REGIONS.items():
                if entry[1] == prefix or entry[1].startswith(prefix + "_"):
                    regions[category] = regions.get(category, 0.) + mib(entry[4], entry[5])
                    break
    if regions:
        values["selected_resident_mib"] = {k: round(v, 3) for k, v in regions.items()}
    return values


def sample(pid):
    try:
        report = subprocess.run(["/usr/bin/vmmap", "-summary", str(pid)], timeout=6,
                                stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                                text=True, errors="replace", env={**os.environ, "LC_ALL": "C"})
    except (OSError, subprocess.TimeoutExpired):
        return {"status": "unavailable"}
    if report.returncode:
        return {"status": "unavailable"}
    return totals(report.stdout) or {"status": "unrecognized format"}
