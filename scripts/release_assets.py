#!/usr/bin/env python3
"""Verify a successful desktop workflow and stage its five assets locally. No uploads."""
import argparse
import hashlib
import io
import json
from pathlib import Path
import plistlib
import re
import stat
import struct
import subprocess
import tarfile
import tempfile
import zipfile

from check_build import ROOT, check_notices, package_version


REPOSITORY = "wudi341/LumaView"
REPOSITORY_ID = 1512732662
PLATFORMS = {"macos-arm64": "Darwin", "windows-x86_64": "Windows", "linux-x86_64": "Linux"}
DOCS = {"LICENSE", "README.md", "THIRD_PARTY.md", "RUST-COPYRIGHT.html", "THIRD-PARTY-NOTICES.txt"}
READBACK = "Exercise native windows and read back Metal or Direct3D textures"
DESKTOP_CHECKS = {
    "macos-arm64": {"Check the packaged macOS application", READBACK},
    "windows-x86_64": {
        "Check the Windows portable executable",
        "Install, check Open With, and uninstall on the disposable Windows runner",
        READBACK,
    },
    "linux-x86_64": {
        "Check Linux D-Bus adapters",
        "Package Linux archive",
        "Check the packaged Linux program in X11 and Wayland",
    },
}
AUDIT_CHECKS = {"review": {
    "Check raw commit identities, tags and repository text",
    "Scan all fetched history for credentials",
    "Check licensed dependencies, sources and advisories",
}}


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def api(path):
    return json.loads(subprocess.check_output(["gh", "api", f"repos/{REPOSITORY}/{path}"]))


def validate_run(run, expected, workflow="native.yml"):
    require(re.fullmatch("[a-f0-9]{40}", expected), "Supply a full expected commit ID")
    for key in ("repository", "head_repository"):
        repo = run[key]
        require(repo["full_name"] == REPOSITORY and repo["id"] == REPOSITORY_ID, "Unexpected repository")
    require(run["status"] == "completed" and run["conclusion"] == "success", f"{workflow} did not pass")
    require(run["event"] == "push" and run["head_branch"] == "main" and run["head_sha"] == expected,
            "The supplied revision was not tested by a main push")
    require(run["path"] == f".github/workflows/{workflow}", "Wrong workflow")


def validate_jobs(run, jobs, required):
    """A green run can still have skipped jobs or conditional verification steps."""
    for name, steps in required.items():
        matches = [job for job in jobs if job["name"] == name]
        require(len(matches) == 1, f"Missing or ambiguous {name} job")
        job = matches[0]
        require(job["run_id"] == run["id"] and job["head_sha"] == run["head_sha"],
                f"Wrong source for {name}")
        require(job["status"] == "completed" and job["conclusion"] == "success",
                f"{name} did not pass")
        passed = {step["name"] for step in job["steps"] if step["conclusion"] == "success"}
        require(steps <= passed, f"Missing successful checks for {name}: {sorted(steps - passed)}")


def run_checks(run, expected):
    validate_run(run, expected)
    jobs = api(f"actions/runs/{run['id']}/jobs?filter=latest&per_page=100")["jobs"]
    common = {"Formatting", "Clippy", "Tests", "Distribution checks", "Release build",
              "Third-party notices", "Store verified desktop build"}
    validate_jobs(run, jobs, {arch: checks | common for arch, checks in DESKTOP_CHECKS.items()})
    reviews = api("actions/workflows/audit.yml/runs?event=push&branch=main"
                  f"&head_sha={expected}&per_page=100")["workflow_runs"]
    require(reviews, "No repository audit for this release commit")
    review = max(reviews, key=lambda r: r["id"])
    validate_run(review, expected, "audit.yml")
    jobs = api(f"actions/runs/{review['id']}/jobs?filter=latest&per_page=100")["jobs"]
    validate_jobs(review, jobs, AUDIT_CHECKS)
    print(f"Verified desktop run {run['id']} and repository audit {review['id']} for {expected}")


def check_member_path(name):
    require("\\" not in name and ":" not in name
            and all(p not in ("", ".", "..") for p in name.removesuffix("/").split("/")),
            "Unexpected archive path")


def read_zip(data, *, executable=None):
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        entries = archive.infolist()
        require(len(entries) <= 100 and sum(i.file_size for i in entries) < 256 * 1024**2,
                "Archive exceeds package limits")
        require(len(entries) == len(set(archive.namelist())), "Duplicate ZIP entry")
        for entry in entries:
            check_member_path(entry.filename)
            mode = entry.external_attr >> 16
            kind = stat.S_IFDIR if entry.is_dir() else stat.S_IFREG
            require(entry.orig_filename == entry.filename and stat.S_IFMT(mode) in (0, kind),
                    "Unexpected ZIP member type")
            if entry.filename == executable:
                require(mode & 0o111, "Missing executable bit")
        return {i.filename: archive.read(i) for i in entries if not i.is_dir()}


def check_manifest(content, files):
    seen = set()
    for line in content.decode("ascii").splitlines():
        digest, name = line.split("  ", 1)
        require(name in files and name not in seen, "Invalid checksum list")
        require(sha(files[name]) == digest, f"Checksum failed for {name}")
        seen.add(name)
    require(seen == set(files), "Incomplete checksum list")


def verify_docs(files, system):
    for name in ("LICENSE", "THIRD_PARTY.md", "README.md"):
        path = ROOT / ("QUICKSTART.md" if name == "README.md" else name)
        require(files[name].decode().replace("\r\n", "\n") == path.read_text(encoding="utf-8"),
                f"{system} does not contain the reviewed {name}")
    check_notices(files["THIRD-PARTY-NOTICES.txt"].decode().replace("\r\n", "\n"), system)
    require(b"Rust Standard Library" in files["RUST-COPYRIGHT.html"], "Missing standard library notices")


def macos(files, prefix, version):
    app, dmg = prefix + ".app.zip", prefix + ".dmg"
    check_manifest(files.pop(prefix + ".sha256"), files)
    require(set(files) == {app, dmg} and files[dmg][-512:-508] == b"koly", "Unexpected macOS assets")
    base = "LumaView.app/Contents/"
    items = read_zip(files[app], executable=base + "MacOS/LumaView")
    names = {"Info.plist", "MacOS/LumaView", "_CodeSignature/CodeResources", "Resources/LumaView.icns"}
    names.update("Resources/" + name for name in DOCS)
    require(set(items) == {base + name for name in names}, "Unexpected application bundle")
    plist = plistlib.loads(items[base + "Info.plist"])
    require(plist["CFBundleIdentifier"] == "io.github.wudi341.LumaView"
            and plist["LumaViewVersion"] == version
            and plist["CFBundleShortVersionString"] == version.split("-")[0]
            and plist["CFBundleVersion"] == version.replace("-beta.", "b"), "Wrong macOS metadata")
    verify_docs({name: items[base + "Resources/" + name] for name in DOCS}, "Darwin")
    exe = items[base + "MacOS/LumaView"]
    require(exe.startswith(bytes.fromhex("cffaedfe0c000001")), "Expected an Apple Silicon Mach-O")
    return files, exe


def windows(files, prefix):
    portable, setup = prefix + "-portable.zip", prefix + "-setup.exe"
    check_manifest(files.pop("SHA256SUMS.txt"), files)
    require(set(files) == DOCS | {"LumaView.exe", portable, setup}, "Unexpected Windows assets")
    archive = read_zip(files[portable])
    require(set(archive) == DOCS | {"LumaView.exe"}, "Unexpected Windows portable files")
    require(all(files[key] == archive[key] for key in archive), "Portable package differs from tested files")
    verify_docs(archive, "Windows")
    exe = archive["LumaView.exe"]
    pe, = struct.unpack_from("<I", exe, 0x3c)
    require(files[setup][:2] == exe[:2] == b"MZ" and exe[pe:pe + 6] == b"PE\0\0\x64\x86", "Wrong PE format")
    return {key: files[key] for key in (portable, setup)}, exe


def linux(files, prefix):
    name = prefix + ".tar.gz"
    check_manifest(files.pop(name + ".sha256"), files)
    require(set(files) == {name}, "Unexpected Linux assets")
    expected = DOCS | {"bin/lumaview", "share/applications/io.github.wudi341.LumaView.desktop",
                       "share/icons/hicolor/scalable/apps/io.github.wudi341.LumaView.svg"}
    items = {}
    with tarfile.open(fileobj=io.BytesIO(files[name]), mode="r:gz") as archive:
        for member in archive:
            check_member_path(member.name)
            require(member.uid == 0 and member.gid == 0, "Unexpected Linux archive ownership")
            if member.isdir():
                require(member.name == prefix or member.name.startswith(prefix + "/"),
                        "Unexpected Linux directory")
                require(member.mode == 0o755, "Unexpected Linux directory permissions")
                continue
            relative = member.name.removeprefix(prefix + "/")
            require(member.isfile() and relative in expected and member.name == prefix + "/" + relative
                    and relative not in items and member.size < 96 * 1024**2, "Unexpected Linux archive member")
            require(member.mode == (0o755 if relative == "bin/lumaview" else 0o644),
                    "Unexpected Linux file permissions")
            items[relative] = archive.extractfile(member).read()
    require(set(items) == expected, "Incomplete Linux archive")
    verify_docs(items, "Linux")
    exe = items["bin/lumaview"]
    require(exe[:6] == b"\x7fELF\x02\x01" and exe[18:20] == b"\x3e\0", "Wrong ELF format")
    return files, exe


def stage(run_id, expected, directory, destination):
    run = api(f"actions/runs/{run_id}")
    require(run["id"] == run_id, "Run mismatch")
    run_checks(run, expected)
    records = api(f"actions/runs/{run_id}/artifacts?per_page=100")["artifacts"]
    version = package_version()
    require(not destination.exists() and not destination.is_symlink(), "Use a new output directory")
    assets = {}
    for arch in PLATFORMS:
        name = f"LumaView-{arch}-{expected}"
        matches = [r for r in records if r["name"] == name]
        require(len(matches) == 1 and not matches[0]["expired"], f"Missing or ambiguous artifact for {arch}")
        record = matches[0]
        context = record["workflow_run"]
        require(context["id"] == run_id and context["head_sha"] == expected
                and context["repository_id"] == context["head_repository_id"] == REPOSITORY_ID,
                "Untrusted artifact source")
        prefix = f"LumaView-{version}-{arch}"
        possible = [directory / (key + ".zip") for key in (prefix, name)]
        local = [f for f in possible if f.is_file() and not f.is_symlink()]
        require(len(local) == 1, f"Supply exactly one GitHub ZIP for {arch}")
        data = local[0].read_bytes()
        require(len(data) == record["size_in_bytes"] and "sha256:" + sha(data) == record["digest"],
                f"GitHub artifact digest failed for {arch}")
        files = read_zip(data)
        if arch == "macos-arm64":
            artifacts, exe = macos(files, prefix, version)
        elif arch == "windows-x86_64":
            artifacts, exe = windows(files, prefix)
        else:
            artifacts, exe = linux(files, prefix)
        print(f"{arch} executable SHA-256 {sha(exe)}")
        assets.update(artifacts)
    require(len(assets) == 5, "Expected five files")
    destination.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=destination.parent) as tmp:
        output = Path(tmp) / "verified"
        output.mkdir()
        manifest = "".join(f"{sha(assets[k])}  {k}\n" for k in sorted(assets))
        for filename, payload in assets.items():
            (output / filename).write_bytes(payload)
        (output / "SHA256SUMS.txt").write_bytes(manifest.encode("ascii"))
        check_manifest(manifest.encode("ascii"), {k: (output / k).read_bytes() for k in assets})
        output.rename(destination)
    print(manifest, end="")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--run", required=True, type=int, help="Native desktop run ID")
    parser.add_argument("--commit", required=True, help="Full reviewed main commit")
    parser.add_argument("--archives", required=True, type=Path, help="Directory with the three GitHub ZIP files")
    parser.add_argument("--output", required=True, type=Path, help="New directory outside the inputs")
    args = parser.parse_args()
    stage(args.run, args.commit, args.archives, args.output)
