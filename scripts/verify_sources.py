#!/usr/bin/env python3
"""Compare a populated Cargo cache to Cargo.lock, without extracting any files.

Run cargo fetch --locked first. Requires Python 3.11+ and Cargo's standard
registry layout. Report package identities and counts, never local file data.
"""
import hashlib
import json
from pathlib import Path, PurePosixPath
import subprocess
import tarfile

from notices import CRATES_IO, LOCAL, ROOT, local_source
from tool_env import run_local


def digest(stream):
    result = hashlib.sha256()
    for chunk in iter(lambda: stream.read(1024 * 1024), b""):
        result.update(chunk)
    return result.digest()


def verify_archive(source, archive, checksum):
    """Check both the archive and Cargo's extracted compiler inputs."""
    if archive.is_symlink() or not archive.is_file() or source.is_symlink() or not source.is_dir():
        raise ValueError("Expected regular registry files")
    with archive.open("rb") as data:
        if digest(data).hex() != checksum:
            raise ValueError("Archive checksum mismatch")
        data.seek(0)
        expected = set()
        size = 0
        with tarfile.open(fileobj=data, mode="r|gz") as members:
            for member in members:
                if member.isdir():
                    continue
                path = PurePosixPath(member.name)
                if (not member.isfile() or "\\" in member.name or path.is_absolute() or
                        ".." in path.parts or len(path.parts) < 2 or path.parts[0] != source.name):
                    raise ValueError("Unexpected crate member")
                relative = path.relative_to(source.name)
                if relative in expected:
                    raise ValueError("Duplicate crate member")
                expected.add(relative)
                target = source / relative
                if target.resolve() != target or not target.is_file() or target.stat().st_size != member.size:
                    raise ValueError("Cached file missing, linked or wrong size")
                with members.extractfile(member) as entry, target.open("rb") as cached:
                    if digest(entry) != digest(cached):
                        raise ValueError("Cached file content mismatch")
                size += member.size
    if PurePosixPath("Cargo.toml") not in expected:
        raise ValueError("Missing package manifest")
    for path in source.rglob("*"):
        if path.is_symlink():
            raise ValueError("Unexpected cached symlink")
        relative = PurePosixPath(path.relative_to(source).as_posix())
        if not path.is_dir() and relative not in expected and relative != PurePosixPath(".cargo-ok"):
            raise ValueError("Unexpected cached file")
    return len(expected), size


def main():
    import tomllib

    entries = tomllib.loads((ROOT / "Cargo.lock").read_text(encoding="utf-8"))["package"]
    meta = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--offline", "--locked", "--all-features", "--format-version", "1"],
        cwd=ROOT))
    packages = {(p["name"], p["version"]): p for p in meta["packages"]}
    if len(entries) != len(packages) or len(meta["packages"]) != len(packages):
        raise ValueError("Ambiguous lockfile or metadata package identity")
    archives = files = size = 0
    seen = set()
    for entry in entries:
        key = entry["name"], entry["version"]
        if key in seen or key not in packages:
            raise ValueError("Unexpected lockfile package identity")
        seen.add(key)
        package = packages[key]
        if entry.get("source") != package["source"]:
            raise ValueError(f"Source mismatch for {key}")
        if package["id"] == meta["resolve"]["root"]:
            if package["source"] or Path(package["manifest_path"]) != ROOT / "Cargo.toml":
                raise ValueError("Unexpected project root")
            continue
        if package["source"] is None:
            local_source(package)
            continue
        if package["source"] != CRATES_IO or key in LOCAL:
            raise ValueError(f"Unreviewed source for {key}")
        source = Path(package["manifest_path"]).parent
        parent = source.parent
        if parent.parent.name != "src" or source.name != "-".join(key):
            raise ValueError(f"Unexpected registry layout for {key}")
        archive = parent.parent.parent / "cache" / parent.name / (source.name + ".crate")
        try:
            count, length = verify_archive(source, archive, entry["checksum"])
        except (ValueError, OSError, tarfile.TarError) as error:
            raise ValueError(f"Check registry cache for {key}") from error
        archives += 1
        files += count
        size += length
    if not archives or not set(LOCAL) <= seen:
        raise ValueError("Review missing registry packages or local adapters")
    print(f"Verified {archives} crates.io archives, {files} files, {size} bytes and "
          f"{len(LOCAL)} reviewed adapter locations.")


if __name__ == "__main__":
    run_local(main)
