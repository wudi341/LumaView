#!/usr/bin/env python3
"""Check local Git objects without sending repository data or printing addresses."""
import argparse
from collections import Counter
import hashlib
import os
import re
import subprocess
import sys


# Exact unmodified third-party copyright notice, including its published attribution.
SEAHASH_NOTICE = "53503412a8d1beb180f3523867bbfb44239d8dc30a6e3874d38e9166185f4892"
ADDRESS = re.compile(rb"[\w.%+-]+@[\w-]+(?:\.[\w-]+)*\.[A-Za-z]{2,}")
NOREPLY = re.compile(rb"(?:[A-Za-z0-9_+.\[\]-]+@users\.noreply\.github\.com|noreply@github\.com)", re.I)
LFS = b"version https://git-lfs.github.com/spec/v1"
MAX_OBJECT = 64 * 1024 * 1024


def git(*args):
    return subprocess.check_output(["git", "--no-replace-objects", *args])


def unsafe_identity(line):
    """Check the raw identity, even if a mailmap masks it in formatted output."""
    match = re.search(rb"<([^<>\n]+)> -?\d+ [+-]\d{4}$", line)
    return not match or not NOREPLY.fullmatch(match[1])


def inspect(kind, data):
    if kind == b"blob" and hashlib.sha256(data).hexdigest() == SEAHASH_NOTICE:
        return None
    if kind == b"blob" and data.startswith(LFS):
        return "unreviewed LFS pointer"
    if kind in (b"tag", b"commit"):
        headers = data.partition(b"\n\n")[0].splitlines()
        required = (b"tagger ",) if kind == b"tag" else (b"author ", b"committer ")
        for prefix in required:
            identities = [line for line in headers if line.startswith(prefix)]
            if len(identities) != 1 or unsafe_identity(identities[0]):
                return "non-noreply or invalid identity"
    if kind == b"blob" and b"\0" in data:
        # Avoid arbitrary character sequences in compressed pixels. Inspect text
        # metadata independently before publishing any new binary artwork.
        return None
    if any(not NOREPLY.fullmatch(m[0]) for m in ADDRESS.finditer(data)):
        return "unreviewed email address"
    return None


def read_objects(oids):
    with subprocess.Popen(["git", "--no-replace-objects", "cat-file", "--batch"],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE) as child:
        try:
            for oid in sorted(oids):
                child.stdin.write(oid + b"\n")
                child.stdin.flush()
                header = child.stdout.readline().split()
                if len(header) != 3 or header[0] != oid:
                    raise ValueError("Missing repository object")
                kind, size = header[1], int(header[2])
                if size > MAX_OBJECT:
                    raise ValueError("Large object requires a separate review")
                content = child.stdout.read(size)
                if len(content) != size or child.stdout.read(1) != b"\n":
                    raise ValueError("Invalid Git object framing")
                yield oid, kind, content
        finally:
            child.stdin.close()
        if child.wait():
            raise ValueError("Git object reader failed")


def audit(staged):
    if git("rev-parse", "--is-shallow-repository").strip() != b"false":
        raise ValueError("Full history required. Fetch all branches and tags first.")
    refs = git("for-each-ref", "--format=%(refname)")
    if inspect(b"ref", refs):
        raise ValueError("Review email-like text in ref names")
    oids = set(git("rev-list", "--objects", "--all", "--no-object-names").splitlines())
    if not oids:
        raise ValueError("No reachable objects")
    if staged:
        for key in ("GIT_AUTHOR_IDENT", "GIT_COMMITTER_IDENT"):
            if unsafe_identity(git("var", key).rstrip()):
                raise ValueError(f"Use your GitHub noreply address for {key}")
        for entry in git("ls-files", "--stage", "-z").split(b"\0"):
            if entry:
                meta, name = entry.split(b"\t", 1)
                mode, oid, stage = meta.split()
                if stage != b"0" or mode == b"160000" or inspect(b"path", name):
                    raise ValueError("Review staged paths, submodules or unresolved files")
                oids.add(oid)
    counts = Counter()
    problems = 0
    for oid, kind, data in read_objects(oids):
        counts[kind.decode()] += 1
        finding = inspect(kind, data)
        if finding:
            problems += 1
            # Print no personal address, path, commit message or source line.
            print(f"{kind.decode()} {oid[:12].decode()} requires review ({finding})", file=sys.stderr)
    print(f"Inspected {dict(counts)}. Objects requiring review: {problems}.")
    return 1 if problems else 0


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--staged", action="store_true", help="Include index and next commit identities")
    # Ignore user ref substitutions and optional partial-clone network access.
    os.environ["GIT_NO_LAZY_FETCH"] = "1"
    try:
        sys.exit(audit(parser.parse_args().staged))
    except (ValueError, subprocess.CalledProcessError) as exc:
        sys.exit(str(exc))
