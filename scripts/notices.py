#!/usr/bin/env python3
"""Collect shipped Rust libraries' declared licenses and packaged notices."""
import json
from pathlib import Path
import subprocess
import sys


def cargo_metadata():
    version = subprocess.check_output(["rustc", "-vV"], text=True)
    host = next(line.split()[1] for line in version.splitlines() if line.startswith("host:"))
    data = subprocess.check_output(["cargo", "metadata", "--format-version", "1", "--locked",
                                    "--filter-platform", host])
    return host, json.loads(data)


def dependencies(tree):
    packages = {p["id"]: p for p in tree["packages"]}
    nodes = {p["id"]: p for p in tree["resolve"]["nodes"]}
    root = tree["resolve"]["root"]
    pending = [root]
    included = set()
    while pending:
        current = pending.pop()
        if current in included:
            continue
        included.add(current)
        for dep in nodes[current]["deps"]:
            if any(item["kind"] is None for item in dep["dep_kinds"]):
                pending.append(dep["pkg"])
    return sorted((packages[key] for key in included if key != root),
                  key=lambda p: (p["name"], p["version"]))


def notice_files(package):
    root = Path(package["manifest_path"]).parent
    files = set()
    for entry in root.iterdir():
        name = entry.name.upper()
        if name.startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT")):
            if entry.is_dir():
                files.update(f for f in entry.iterdir() if f.is_file())
            elif entry.is_file():
                files.add(entry)
    if package["license_file"]:
        path = root / package["license_file"]
        if path.is_file():
            files.add(path)
    for path in sorted(files):
        if path.is_symlink() or not path.resolve().is_relative_to(root.resolve()):
            continue
        yield path.relative_to(root), path.read_text(encoding="utf-8", errors="replace").strip()


def main():
    host, tree = cargo_metadata()
    rows = dependencies(tree)
    destination = Path(sys.argv[1])
    destination.parent.mkdir(parents=True, exist_ok=True)
    root = Path(__file__).resolve().parents[1] / "packaging/notices"
    extra = json.loads((root / "index.json").read_text())
    mit = (root / "mit-terms.txt").read_text()
    count = 0
    with destination.open("w", encoding="utf-8", newline="\n") as out:
        print(f"LumaView · Third-party notices · {host}\n", file=out)
        print("Generated from the locked normal Cargo dependency graph.\n", file=out)
        for package in rows:
            name = package["name"]
            version = package["version"]
            print("=" * 72, file=out)
            print(name, version, package["license"] or "See license file", file=out)
            print(f"https://crates.io/crates/{name}/{version}", file=out)
            if package["repository"]:
                print(package["repository"], file=out)
            files = list(notice_files(package))
            if not files:
                record = extra.get(f"{name}@{version}")
                if record:
                    print(record["url"], file=out)
                    path = root / record["file"]
                    files.append((path.name, path.read_text(encoding="utf-8")))
                if not files or record["file"] == "objc2.txt":
                    if not files:
                        count += 1
                        print(f"Review original notices for {name} {version}", file=sys.stderr)
                    if "MIT" in str(package["license"]):
                        if package["authors"]:
                            print("Authors listed in the manifest:", ", ".join(package["authors"]), file=out)
                        files.append(("MIT terms · https://spdx.org/licenses/MIT.html", mit))
            for path, text in files:
                print(f"\n{path}\n{text}\n", file=out)
    print(f"{len(rows)} packages, {count} requiring upstream attribution review")


if __name__ == "__main__":
    main()
