#!/usr/bin/env python3
"""Drive the native-session test binary on a disposable graphical desktop.

This writes the desktop clipboard. It must not be run on a shared desktop.
"""
import argparse
import hashlib
import os
from pathlib import Path
import platform
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]


def driver_digest(binary):
    digest = hashlib.sha256()
    with binary.open("rb") as source:
        for block in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def check_driver(binary):
    digest = driver_digest(binary)
    info = subprocess.check_output([binary, "--build-info"], encoding="utf-8", timeout=15)
    if "native-session=true" not in info.splitlines():
        raise ValueError("Use a separate build with the native-session feature")
    return digest


def last_checkpoint(output):
    # TimeoutExpired can return bytes even when text output was requested.
    if isinstance(output, bytes):
        output = output.decode("utf-8", errors="replace")
    for line in reversed((output or "").splitlines()):
        if line.startswith("Verified "):
            return line[:160]
    return "No completed checks"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", required=True, type=Path)
    parser.add_argument("--frames", type=Path)
    parser.add_argument("--large-detail", action="store_true",
                        help="Verify 8K fine lines, 4K fit recovery, scale changes and a navigation pause")
    parser.add_argument("--windows-dialogs", action="store_true",
                        help="Exercise the test process's file dialogs on a hosted Windows runner")
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    digest = check_driver(binary)
    with tempfile.TemporaryDirectory(prefix="lumaview-native-") as tmp:
        root = Path(tmp)
        fixtures = ROOT / "tests/fixtures"
        album = root / "Local images"
        album.mkdir()
        for source, target in [
            ("rgb/tiles.png", "图 1 #.png"),
            ("tiles.avif", "图 2 #.avif"),
            ("animated/rgb.gif", "图 10 #.gif"),
        ]:
            shutil.copyfile(fixtures / source, album / target)

        extra = []
        if args.large_detail:
            name = "measure.exe" if platform.system() == "Windows" else "measure"
            measure = ROOT / "target/release/examples" / name
            subprocess.run([measure, root / "large", "--native"], check=True, timeout=90)
            subprocess.run([measure, root / "sequence", "--large", "4"], check=True, timeout=90)
            subprocess.run([measure, root / "compact", "--large-4k", "4"], check=True, timeout=90)
            subprocess.run([measure, root / "png", "--png-4k"], check=True, timeout=90)
            sequence = root / "sequence/browse"
            for photo in ("1920x1080.jpg", "3840x2160.jpg"):
                shutil.copyfile(root / "large" / photo, sequence / photo)
            # The next fit must depend on the arriving photo, even when
            # the preceding photo had a different resolution.
            shutil.copyfile(root / "large/1920x1080.jpg", root / "compact/browse/photo1b.jpg")
            extra = list((root / "large").iterdir())
            extra.extend(sequence.iterdir())
            extra.extend((root / "compact/browse").iterdir())
            extra.append(root / "png/large.png")

        def signatures():
            return {p.relative_to(root): hashlib.sha256(p.read_bytes()).digest()
                    for p in [*album.iterdir(), *extra]}

        initial = signatures()
        if driver_digest(binary) != digest:
            raise RuntimeError("The native test binary changed while preparing fixtures")
        print(f"Testing {binary.name} on {platform.system()} · SHA-256 {digest}", flush=True)
        env = {**os.environ, "XDG_CONFIG_HOME": str(root / "prefs")}
        if args.large_detail:
            env["LUMAVIEW_TEST_DETAIL"] = str(root / "large/8192x5462.jpg")
            env["LUMAVIEW_TEST_BURST"] = str(sequence)
            env["LUMAVIEW_TEST_4K"] = str(root / "compact/browse")
            env["LUMAVIEW_TEST_PNG_FIT"] = str(root / "png/large.png")
        if args.frames:
            args.frames.mkdir(parents=True, exist_ok=True)
            env["LUMAVIEW_FRAME_DIR"] = str(args.frames.resolve())
        command = [binary, "--native-session", album]
        try:
            if args.windows_dialogs:
                from windows_dialogs import check_dialogs
                result = check_dialogs(command, root, env, album / "图 2 #.avif")
            else:
                result = subprocess.run(command, cwd=root, timeout=180,
                                        capture_output=True, encoding="utf-8", errors="replace",
                                        env=env)
        except subprocess.TimeoutExpired as error:
            output = error.stdout
            log = root / "native-session.log"
            if args.windows_dialogs and log.is_file():
                output = log.read_bytes()
            raise TimeoutError(f"Native session timed out. {last_checkpoint(output)}") from None
        if driver_digest(binary) != digest:
            raise RuntimeError("The native test binary changed during this run")
        print(result.stdout, flush=True)
        if result.stderr:
            print(result.stderr, flush=True)
        if result.returncode or "Native session passed" not in result.stdout:
            raise SystemExit(f"Native session failed ({result.returncode})")
        if platform.system() in ("Darwin", "Windows") and result.stdout.count("Verified native RGBA readback") != 2:
            raise SystemExit("Missing platform renderer readback")
        if args.large_detail:
            if "Verified GPUI scale override" not in result.stdout:
                raise SystemExit("Missing simulated scale checks")
            if "Verified warm resume and return to single steps" not in result.stdout:
                raise SystemExit("Missing burst navigation checks")
            if "Verified 4K fit matches a fresh decode" not in result.stdout:
                raise SystemExit("Missing 4K preview recovery")
            if "Verified full 1080p between 4K photos" not in result.stdout:
                raise SystemExit("Missing mixed-resolution fit check")
            if "Verified stable 4K PNG texture" not in result.stdout:
                raise SystemExit("Missing single-decode PNG fit check")
            if platform.system() in ("Darwin", "Windows") and not all(
                    f"Verified 8192 JPEG {kind} strip" in result.stdout for kind in ("fit", "detail")):
                raise SystemExit("Missing fine line measurements")
        if signatures() != initial:
            raise SystemExit("Source files were changed by the viewer")
        print(f"Verified all {len(initial)} original files after the native session.")


if __name__ == "__main__":
    from tool_env import run_local
    run_local(main)
