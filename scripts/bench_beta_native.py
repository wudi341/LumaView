#!/usr/bin/env python3
"""Compare packaged viewers on the same desktop. Fetch and execution are separate commands."""
import argparse
import json
import os
from pathlib import Path
import platform
import subprocess
import tarfile
import tempfile
import time

from bench_gallery_native import measure as navigate, numbered_digest, numbered_hashes, timing_by_resolution
from bench_native import OS, ROOT, measure
from bench_pair_x11 import album_digest, digest, order, stats
from check_build import TARGETS, check_report
from release_assets import PLATFORMS, REPOSITORY, read_zip, require, sha
from tool_env import run_local

VERSION = "1.0.0-beta.1"
REVISION = "8528d7dead8cfe0c16eb52cb243da60e8c8b6dbf"
TAG_OBJECT = "25adc945b6465e3b93f4f8bfdb9b59138203c42e"
RECORD = ROOT / "docs/validation" / VERSION / REVISION[:7] / "builds.json"
RECORD_DIGEST = "d8426dfa27e9e7d9382bcea7197ba36ec9dcca71b1d78ecf002023a310a39b32"
SUFFIX = {"Windows": "-portable.zip", "Darwin": ".app.zip", "Linux": ".tar.gz"}
COUNT = 300


def reference(system):
    """Only use the exact first prerelease, including the inner executable hash."""
    raw = RECORD.read_bytes().replace(b"\r\n", b"\n")
    require(sha(raw) == RECORD_DIGEST, "The recorded beta manifest changed")
    info = json.loads(raw)
    require(info["repository"] == REPOSITORY and info["version"] == VERSION
            and info["commit"] == REVISION and info["tag_object"] == TAG_OBJECT
            and info["prerelease"], "Unexpected release record")
    job, = (j for j in info["jobs"] if PLATFORMS[j["arch"]] == system)
    name = f"LumaView-{VERSION}-{job['arch']}{SUFFIX[system]}"
    return name, info["assets"][name], job["executable_sha256"]


def check_archive(archive, system):
    _, asset, _ = reference(system)
    require(archive.is_file() and not archive.is_symlink() and archive.stat().st_size == asset["bytes"]
            and digest(archive) == asset["sha256"], "Incorrect beta package")


def fetch(archive):
    name, asset, _ = reference(OS)
    host = f"https://github.com/{REPOSITORY}"
    tag = f"refs/tags/v{VERSION}"
    refs = subprocess.check_output(
        ["git", "ls-remote", "--tags", host + ".git", tag, tag + "^{}"], text=True, timeout=60,
        env={**os.environ, "GIT_TERMINAL_PROMPT": "0"})
    require(sorted(refs.splitlines()) == sorted([f"{TAG_OBJECT}\t{tag}", f"{REVISION}\t{tag}^{{}}"]),
            "Unexpected beta tag")
    with tempfile.TemporaryDirectory(dir=archive.parent) as tmp:
        path = Path(tmp) / name
        subprocess.run(["curl", "-q", "--proto", "=https", "--proto-redir", "=https", "--fail",
                        "--location", "--silent", "--show-error", "--max-time", "120", "--retry", "2",
                        "--max-filesize", str(asset["bytes"]), "--output", path,
                        f"{host}/releases/download/v{VERSION}/{name}"], check=True, timeout=390)
        check_archive(path, OS)
        with archive.open("xb") as output:
            output.write(path.read_bytes())
    check_archive(archive, OS)
    print(f"Verified {name} from {REVISION} and release archive SHA-256 {asset['sha256']}")


def unpack(archive, root):
    check_archive(archive, OS)
    name, _, expected = reference(OS)
    if OS == "Darwin":
        member = "LumaView.app/Contents/MacOS/LumaView"
        data = read_zip(archive.read_bytes(), executable=member)[member]
        require(sha(data) == expected, "Unexpected Apple executable")
        subprocess.run(["ditto", "-x", "-k", archive, root], check=True, timeout=30)
        subprocess.run(["codesign", "--verify", "--strict", root / "LumaView.app"], check=True, timeout=30)
        program = root / member
    else:
        if OS == "Windows":
            data = read_zip(archive.read_bytes())["LumaView.exe"]
        else:
            member = name.removesuffix(".tar.gz") + "/bin/lumaview"
            with tarfile.open(archive, mode="r:gz") as files:
                with files.extractfile(member) as executable:
                    data = executable.read()
        require(sha(data) == expected, "Unexpected beta executable")
        program = root / ("LumaView.exe" if OS == "Windows" else "lumaview")
        with program.open("xb") as output:
            output.write(data)
        if OS == "Linux":
            program.chmod(0o700)
    require(digest(program) == expected, "Extracted beta changed")
    return program


def calibrate(packaged):
    """Use the most frequent packaged 8K size before running either comparison."""
    samples = packaged["samples"]["8192x5462"]
    require(len(samples) == 3, "Expected three packaged 8K measurements")
    states = {(s["device"], s["scale"], s["viewport_pixels"].split("x")[0]) for s in samples}
    require(len(states) == 1, "Packaged display, scale or viewport width changed")
    sizes = [s["viewport_pixels"] for s in samples]
    target = max(sizes, key=sizes.count)
    require(sizes.count(target) >= 2, f"No consistent 8K viewport in {sizes}")
    return dict(device=samples[0]["device"], scale=samples[0]["scale"], viewport_pixels=target)


def matched_series(result, group, order, visit, *, launch=False):
    """Keep equal-sized observations in order. A duration never triggers a repeat."""
    calibration = result["calibration"]
    target = calibration["viewport_pixels"]
    mac = result["system"] == "Darwin"
    rejected = result["other_launch_viewports" if launch else "other_viewports"]
    limit = 16 if launch else 6
    samples = []
    for position, key in enumerate(order):
        for attempt in range(3):
            if mac:
                time.sleep(result["settle_seconds"])
            row = visit(key)
            actual = row["viewport_pixels"]
            scale = row["scale" if launch else "dpi_scale"]
            hardware_ok = (row["device"] == calibration["device"] and scale == calibration["scale"]
                           and (launch or row["logical_processors"] ==
                                result["gallery_warmups"]["A"]["logical_processors"]))
            if actual == target and hardware_ok:
                samples.append(row)
                break
            # Retain the full observation with the original build and position.
            # Processor checks and all input checks run even for unmatched rows.
            rejected.append(dict(group=group, position=position, build=key, trial=row))
            require(hardware_ok, f"{group} device, scale or processor count changed at slot {position}")
            print(f"{group} slot {position} build {key} measured {actual}, expected {target}", flush=True)
            require(mac and actual.split("x")[0] == target.split("x")[0]
                    and attempt < 2 and len(rejected) <= limit,
                    f"Unexpected viewport {actual}, calibrated to {target}")
    require(len(samples) == len(order) and all(t["viewport_pixels"] == target for t in samples),
            "Incomplete series at calibrated viewport")
    return samples


def measure_galleries(programs, root, numbered, inputs, dense, dense_sha, result):
    warmups = result["gallery_warmups"] = {}

    def visit(key, large):
        if large:
            row = navigate(programs[key], root, dense, 100)
            require(row["files"] == 32 and album_digest(dense) == dense_sha, "Large images changed")
        else:
            row = navigate(programs[key], root, numbered, 0, numbered=True)
            require(row["files"] == COUNT and numbered_hashes(numbered) == inputs, "Test album changed")
        return row

    for key in ("A", "B"):
        print(f"Warmup {key}, excluded from both gallery comparisons", flush=True)
        if result["settle_seconds"]:
            time.sleep(result["settle_seconds"])
        warmups[key] = row = visit(key, False)
        reference = result["calibration"]
        require(row["device"] == reference["device"] and row["dpi_scale"] == reference["scale"]
                and row["logical_processors"] == warmups["A"]["logical_processors"],
                "Warmup device, scale or processor count changed")
    for group in ("trials", "dense_trials"):
        result[group] = matched_series(result, group, result["gallery_order"],
                                       lambda key: visit(key, group == "dense_trials"))


def compare(archive, candidate, report, root, *, evidence=None):
    packaged = json.loads(report.read_text(encoding="utf-8"))
    revision = os.environ.get("GITHUB_SHA")
    if revision is not None:
        require(subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip() == revision,
                "Unexpected checkout")
    require(packaged["revision"] == revision and packaged["system"] == OS
            and packaged["machine"] == platform.machine()
            and packaged["sha256"] == digest(candidate), "Candidate differs from the verified package")
    calibration = calibrate(packaged)
    print(f"Calibrated viewport {calibration['viewport_pixels']} at {calibration['scale']}x", flush=True)
    old = unpack(archive, root)
    programs = {"A": old, "B": candidate}
    hashes = {"A": reference(OS)[2], "B": packaged["sha256"]}
    require(hashes["A"] != hashes["B"], "Expected two different builds")
    for key, binary in programs.items():
        build = subprocess.check_output([binary, "--build-info"], text=True, timeout=15)
        if key == "B":
            check_report(build, OS)
        else:
            system, arch, _ = TARGETS[OS]
            require(build.splitlines()[:5] == [f"LumaView {VERSION}", f"os={system}", f"arch={arch}",
                                               "heic=false", "native-session=false"], "Invalid beta features")
    generator = ROOT / "target/release/examples" / ("measure.exe" if OS == "Windows" else "measure")
    album, portraits, numbered = root / "photos", root / "portraits", root / "numbered"
    large = root / "large"
    for folder, flags in ((album, ["--native"]), (portraits, ["--portraits"]),
                          (large, ["--large", "32"]),
                          (numbered, ["--endurance", str(COUNT)])):
        subprocess.run([generator, folder, *flags], check=True, timeout=180)
    # The unnumbered gallery protocol checks the source dimensions against
    # the directory name. Only rename the newly generated fixture directory.
    dense = (large / "browse").rename(large / "8192x5462")
    dense_sha = album_digest(dense)
    inputs = numbered_hashes(numbered)
    require(len(inputs) == COUNT, "Incorrect number of inputs")
    launches, galleries = order(4), order(2)
    result = {} if evidence is None else evidence
    result.update(system=OS, machine=platform.machine(), revision=revision, baseline_revision=REVISION,
                  sha256=hashes, launch_order=launches, photos={}, gallery_order=galleries,
                  calibration=calibration, settle_seconds=4 if OS == "Darwin" else 0,
                  other_launch_viewports=[], other_viewports=[],
                  ordered_jpeg_digests_sha256=numbered_digest(inputs), dense_input_sha256=dense_sha)
    photos = [*sorted(album.iterdir()), *sorted(portraits.iterdir())]
    expected = {"1920x1080.jpg", "3840x2160.jpg", "8192x5462.jpg", "4000x6000.tiff", "4000x6000.webp"}
    require(len(photos) == len(expected) and {f.name for f in photos} == expected,
            "Unexpected launch fixtures")
    for photo in photos:
        before = digest(photo)
        samples = matched_series(result, photo.name, launches, lambda k: measure(programs[k], photo), launch=True)
        require(digest(photo) == before, "Launch image changed")
        result["photos"][photo.name] = dict(sha256=before, samples=samples)
        textures = {s["initial_texture"] for s in samples}
        require(len(textures) == 1, f"Launch resolution changed on {photo.name}: {sorted(textures)}")
        for key in programs:
            times = [s["frame_ms"] for k, s in zip(launches, samples) if k == key]
            print(f"{key} {photo.name} startup ms {stats(times)}", flush=True)
    measure_galleries(programs, root, numbered, inputs, dense, dense_sha, result)
    for key, binary in programs.items():
        require(digest(binary) == hashes[key], "Program changed during comparison")
        timings = [n for k, t in zip(galleries, result["trials"]) if k == key for n in t["samples_ms"]]
        print(f"{key} switch ms {timing_by_resolution(timings, COUNT)}", flush=True)
        dense_times = [n for k, t in zip(galleries, result["dense_trials"]) if k == key for n in t["samples_ms"]]
        print(f"{key} consecutive 8K ms {stats(dense_times)}", flush=True)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(required=True, dest="action")
    commands.add_parser("fetch").add_argument("archive", type=Path)
    run = commands.add_parser("run")
    run.add_argument("archive", type=Path)
    run.add_argument("--binary", type=Path, required=True)
    run.add_argument("--startup", type=Path, required=True)
    run.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    if args.action == "fetch":
        fetch(args.archive)
        return
    data = {}
    try:
        with tempfile.TemporaryDirectory(prefix="lumaview-beta-") as tmp:
            compare(args.archive.absolute(), args.binary.resolve(strict=True),
                    args.startup, Path(tmp), evidence=data)
    except (ValueError, RuntimeError, subprocess.SubprocessError):
        if data:
            write_observations(args.output.with_suffix(".incomplete.json"), data)
        raise
    write_observations(args.output, data)


def write_observations(path, data):
    with path.open("x", encoding="utf-8") as out:
        json.dump(data, out, indent=2, allow_nan=False)
        out.write("\n")


if __name__ == "__main__":
    run_local(main)
