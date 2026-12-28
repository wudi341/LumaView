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


def measure_galleries(programs, root, numbered, inputs, dense, dense_sha, result):
    """Prime each viewer once. Never select or retry a trial based on latency."""
    def mixed(key):
        trial = navigate(programs[key], root, numbered, 0, numbered=True)
        require(trial["files"] == COUNT and numbered_hashes(numbered) == inputs, "Test album changed")
        return trial

    # Hosted macOS can adjust the content height after the first long-lived
    # gallery window. Keep both complete warmups, outside the balanced blocks.
    warmups = result["gallery_warmups"] = {}
    for key in ("A", "B"):
        print(f"Warmup {key}, excluded from both gallery comparisons", flush=True)
        warmups[key] = mixed(key)
    order = result["gallery_order"]
    result["trials"] = [mixed(key) for key in order]
    result["dense_trials"] = []
    for key in order:
        trial = navigate(programs[key], root, dense, 100)
        require(trial["files"] == 32 and album_digest(dense) == dense_sha, "Large images changed")
        result["dense_trials"].append(trial)
    timed = result["trials"] + result["dense_trials"]
    devices = {(t["logical_processors"], t["dpi_scale"], t["device"])
               for t in [*warmups.values(), *timed]}
    require(len(devices) == 1, "Gallery device, scale or processor count changed")
    viewports = {t["viewport_pixels"] for t in timed}
    require(len(viewports) == 1, f"Gallery viewport changed across measured runs: {sorted(viewports)}")


def compare(archive, candidate, report, root):
    packaged = json.loads(report.read_text(encoding="utf-8"))
    revision = os.environ.get("GITHUB_SHA")
    if revision is not None:
        require(subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip() == revision,
                "Unexpected checkout")
    require(packaged["revision"] == revision and packaged["system"] == OS
            and packaged["machine"] == platform.machine()
            and packaged["sha256"] == digest(candidate), "Candidate differs from the verified package")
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
    result = dict(system=OS, machine=platform.machine(), revision=revision, baseline_revision=REVISION,
                  sha256=hashes, launch_order=launches, photos={}, gallery_order=galleries,
                  ordered_jpeg_digests_sha256=numbered_digest(inputs), dense_input_sha256=dense_sha)
    photos = [*sorted(album.iterdir()), *sorted(portraits.iterdir())]
    expected = {"1920x1080.jpg", "3840x2160.jpg", "8192x5462.jpg", "4000x6000.tiff", "4000x6000.webp"}
    require(len(photos) == len(expected) and {f.name for f in photos} == expected,
            "Unexpected launch fixtures")
    for photo in photos:
        before = digest(photo)
        samples = [measure(programs[key], photo) for key in launches]
        require(digest(photo) == before, "Launch image changed")
        display = {(s["viewport_pixels"], s["scale"], s["device"]) for s in samples}
        require(len(display) == 1, "Launch display changed")
        require(len({s["initial_texture"] for s in samples}) == 1, "Launch resolution changed")
        result["photos"][photo.name] = dict(sha256=before, samples=samples)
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
    with tempfile.TemporaryDirectory(prefix="lumaview-beta-") as tmp:
        result = compare(args.archive.absolute(), args.binary.resolve(strict=True),
                         args.startup, Path(tmp))
    with args.output.open("x", encoding="utf-8") as out:
        json.dump(result, out, indent=2, allow_nan=False)
        out.write("\n")


if __name__ == "__main__":
    run_local(main)
