#!/usr/bin/env python3
"""Verify one freshly created macOS disk image before it can enter dist."""
import os
from pathlib import Path
import subprocess
import sys
import time

from bench_pair_x11 import digest
from tool_env import run_local

BUSY = "hdiutil: verify failed - Resource temporarily unavailable"


def verify(image):
    if image.is_symlink() or not image.is_file() or image.stat().st_size == 0:
        raise ValueError("Expected a non-empty regular disk image")
    path = image.resolve(strict=True)
    original = digest(path)
    # A freshly created image can briefly be unavailable to the next process.
    # Only retry that specific diagnostic. Bad checksums and timeouts propagate.
    for delay in (0, 1, 2, 4):
        if delay:
            print(f"Disk image temporarily unavailable. Retrying in {delay} s.", flush=True)
            time.sleep(delay)
        result = subprocess.run(
            ["/usr/bin/hdiutil", "verify", str(path)], capture_output=True, timeout=90,
            env={**os.environ, "LC_ALL": "C"}, encoding="utf-8", errors="replace")
        sys.stdout.write(result.stdout)
        sys.stderr.write(result.stderr)
        if path.is_symlink() or digest(path) != original:
            raise ValueError("Disk image changed during verification")
        if result.returncode == 0:
            return
        messages = (result.stderr + "\n" + result.stdout).splitlines()
        failures = [line for line in messages if line.startswith("hdiutil: verify failed")]
        if result.returncode != 1 or failures != [BUSY]:
            result.check_returncode()
    result.check_returncode()


if __name__ == "__main__":
    run_local(verify, Path(sys.argv[1]))
