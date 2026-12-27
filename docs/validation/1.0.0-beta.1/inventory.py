"""Compare the current locked dependencies with the reviewed beta inventory."""
import csv
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
import tomllib


ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))
from check_build import package_version
from notices import LOCAL, dependencies, local_source, notice_files
from tool_env import run_local


TARGETS = {
    "macos_arm64": "aarch64-apple-darwin",
    "windows_x86_64": "x86_64-pc-windows-msvc",
    "linux_x86_64": "x86_64-unknown-linux-gnu",
}


def metadata(*options):
    return json.loads(subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--locked", *options], cwd=ROOT))


def key(package):
    return package["name"], package["version"]


def normal_tree(target, *extra):
    """Read the default-feature normal edges independently of cargo metadata."""
    listing = subprocess.check_output([
        "cargo", "tree", "--locked", "--target", target, "--edges", "normal",
        "--color", "never", "--prefix", "none", "--format", "{p}", *extra,
    ], cwd=ROOT, text=True, encoding="utf-8").splitlines()
    if not listing or listing[0] != f"lumaview v{package_version()} ({ROOT})":
        raise ValueError("Expected the application in this checkout as tree root")
    keys = set()
    for line in listing[1:]:
        match = re.fullmatch(r"([\w-]+) v([\w.+-]+)(?: \((.+?)\))?(?: \(\*\))?", line)
        if not match:
            raise ValueError(f"Unrecognized cargo tree entry for {target}")
        name, version, suffix = match.groups()
        directory = LOCAL.get((name, version))
        if directory:
            if suffix != str(ROOT / directory):
                raise ValueError(f"Unexpected local path for {name}")
        elif suffix not in (None, "proc-macro", "*"):
            raise ValueError(f"Unreviewed source for {name}")
        keys.add((name, version))
    if not keys:
        raise ValueError(f"Empty dependency tree for {target}")
    return keys


def check_coverage(normal):
    union = set()
    for column, target in TARGETS.items():
        tree = normal_tree(target)
        if missing := tree - normal[column]:
            raise ValueError(f"Missing from {target} notices: {sorted(missing)}")
        if column == "macos_arm64" and tree != normal_tree(target, "--features", "runtime-shaders"):
            raise ValueError("Review runtime shader dependencies separately")
        union.update(tree)
        print(f"{target}  tree {len(tree)}  notice inventory {len(normal[column])}", file=sys.stderr)
    print(f"Distinct tree entries {len(union)}  inventory {len(set.union(*normal.values()))}",
          file=sys.stderr)


def local_digest(directory):
    """Digest the complete local package in relative path order."""
    digest = hashlib.sha256()
    for path in sorted(directory.rglob("*"), key=lambda p: p.relative_to(directory).as_posix()):
        if path.is_symlink():
            raise ValueError("Review symbolic link in local adapter")
        if path.is_file():
            digest.update(path.relative_to(directory).as_posix().encode("utf-8") + b"\0")
            digest.update(hashlib.sha256(path.read_bytes()).digest())
    return digest.hexdigest()


def generate():
    lock = tomllib.loads((ROOT / "Cargo.lock").read_text(encoding="utf-8"))
    if [key(p) for p in lock["package"] if p["name"] == "lumaview"] != [("lumaview", package_version())]:
        raise ValueError("Expected one application matching the checked-out manifest")
    packages = {key(p): p for p in metadata("--all-features")["packages"]}
    if len(packages) != len(lock["package"]) or set(packages) != {key(p) for p in lock["package"]}:
        raise ValueError("The package identities do not match Cargo.lock")
    normal = {column: {key(p) for p in dependencies(metadata("--filter-platform", target))}
              for column, target in TARGETS.items()}
    check_coverage(normal)
    extra = json.loads((ROOT / "packaging/notices/index.json").read_text(encoding="utf-8"))
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(["source_sha256", "crate", "version", "license_as_declared", *normal, "notice_origin"])
    for entry in sorted(lock["package"], key=key):
        name, version = key(entry)
        if name == "lumaview":
            continue
        package = packages[key(entry)]
        flags = [int(key(entry) in platform) for platform in normal.values()]
        if "source" not in entry:
            directory = local_source(package)
            if flags != [0, 0, 1] or not list(notice_files(package)):
                raise ValueError(f"Review local license and target selection of {name}")
            writer.writerow([local_digest(ROOT / directory), name, version, package["license"],
                             *flags, directory])
            continue
        if entry["source"] != "registry+https://github.com/rust-lang/crates.io-index":
            raise ValueError(f"Review non-registry source of {name}")
        origin = "outside normal graphs"
        if any(flags):
            origin = "crate"
            if not list(notice_files(package)):
                origin = "packaging/notices/" + extra[f"{name}@{version}"]["file"]
        writer.writerow([entry["checksum"], name, version, package["license"], *flags, origin])


if __name__ == "__main__":
    run_local(generate)
