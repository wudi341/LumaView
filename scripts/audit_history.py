#!/usr/bin/env python3
"""Check local Git objects without sending repository data or printing addresses."""
import argparse
from collections import Counter
import hashlib
import html
import os
import re
import subprocess
import sys
from urllib.parse import unquote_to_bytes


# Only these exact byte sequences have been reviewed. Editing even one
# byte, including appended metadata, puts the entire object back in scope.
REVIEWED = {
    # Original seahash copyright notice with the upstream attribution.
    "53503412a8d1beb180f3523867bbfb44239d8dc30a6e3874d38e9166185f4892",
    # docs/screenshots/viewer.png has nine coincidental bytes in a compressed
    # IDAT chunk at offset 343171. There are no PNG text chunks in this file.
    "ae2869e213f0cbb9a8e409f9e3c4f5a183de1dfac78c853feae28a444eb90a24",
}
# Start at a token boundary to avoid trying every suffix of long encoded lines.
ADDRESS = re.compile(rb"(?<![\w.%+-])[\w.%+-]+@[\w-]+(?:\.[\w-]+)*\.[A-Za-z]{2,}")
NOREPLY = re.compile(rb"(?:[A-Za-z0-9_+.\[\]-]+@users\.noreply\.github\.com|noreply@github\.com)", re.I)
LFS = b"version https://git-lfs.github.com/spec/v1"
MAX_OBJECT = 64 * 1024 * 1024
ESCAPE = re.compile(rb"\\(?:x|u00|U000000)([0-9A-Fa-f]{2})")
CHUNK = 64 * 1024


def git(*args):
    return subprocess.check_output(["git", "--no-replace-objects", *args])


def has_address(data):
    return b"@" in data and any(not NOREPLY.fullmatch(m[0]) for m in ADDRESS.finditer(data))


def encoded_address(data):
    """One layer of common URL, HTML and literal escapes. Never execute input."""
    if not any(mark in data for mark in (b"%40", b"&#", b"&commat;", b"\\x40",
                                          b"\\u0040", b"\\U00000040", b"\xef\xbc\xa0")):
        return False
    # Avoid building an unbounded intermediate list of percent-encoded
    # fragments. Overlap covers an encoded address spanning a chunk edge.
    for offset in range(0, len(data), CHUNK):
        part = data[offset:offset + CHUNK + 4096]
        if b"%" in part:
            part = unquote_to_bytes(part)
        if b"&" in part:
            part = html.unescape(part.decode("utf-8", "replace")).encode()
        part = ESCAPE.sub(lambda m: bytes([int(m[1], 16)]), part)
        if has_address(part.replace(b"\xef\xbc\xa0", b"@")):
            return True
    return False


def unsafe_identity(line):
    """Check the raw identity, even if a mailmap masks it in formatted output."""
    match = re.search(rb"<([^<>\n]+)> -?\d+ [+-]\d{4}$", line)
    if not match or not NOREPLY.fullmatch(match[1]):
        return True
    display_name = line[:match.start()]
    return has_address(display_name) or encoded_address(display_name)


def inspect_tree(data, oid_bytes):
    """A tree stores mode, space, path component, NUL and a raw object ID."""
    offset = 0
    while offset < len(data):
        end = data.find(b"\0", offset)
        if end < 0 or end + 1 + oid_bytes > len(data):
            return "invalid tree entry"
        mode, _, name = data[offset:end].partition(b" ")
        if not name or mode not in (b"100644", b"100755", b"40000", b"120000"):
            return "unreviewed tree entry or submodule"
        if inspect(b"path", name):
            return "unreviewed email address in path"
        offset = end + 1 + oid_bytes
    return None


def inspect(kind, data, oid_bytes=20):
    if kind == b"tree":
        return inspect_tree(data, oid_bytes)
    if kind == b"blob" and hashlib.sha256(data).hexdigest() in REVIEWED:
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
    if has_address(data):
        return "unreviewed email address"
    if encoded_address(data):
        return "unreviewed encoded address"
    # Inspect plain ASCII in binary metadata and NUL-interleaved ASCII
    # (e.g. UTF-16 LE/BE). Compressed metadata still needs format review.
    if kind == b"blob" and b"\0" in data:
        joined = data.replace(b"\0", b"")
        if has_address(joined) or encoded_address(joined):
            return "unreviewed NUL-separated address"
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
        finding = inspect(kind, data, len(oid) // 2)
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
