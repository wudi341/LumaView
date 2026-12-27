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


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", required=True, type=Path)
    parser.add_argument("--frames", type=Path)
    parser.add_argument("--large-detail", action="store_true",
                        help="Use measure to verify 8192 JPEG fine lines and simulated scale changes")
    parser.add_argument("--windows-dialogs", action="store_true",
                        help="Exercise the test process's file dialogs on a hosted Windows runner")
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    with tempfile.TemporaryDirectory(prefix="lumaview-native-") as tmp:
        root = Path(tmp)
        fixtures = ROOT / "tests/fixtures"
        album = root / "Local images"
        album.mkdir()
        for source, target in [
            ("tiles.heic", "图 1 #.heic"),
            ("tiles.avif", "图 2 #.avif"),
            ("animated/rgb.gif", "图 10 #.gif"),
        ]:
            shutil.copyfile(fixtures / source, album / target)

        extra = []
        if args.large_detail:
            name = "measure.exe" if platform.system() == "Windows" else "measure"
            subprocess.run([ROOT / "target/release/examples" / name, root / "large", "--native"],
                           check=True, timeout=90)
            extra = list((root / "large").iterdir())

        def signatures():
            return {p.relative_to(root): hashlib.sha256(p.read_bytes()).digest()
                    for p in [*album.iterdir(), *extra]}

        initial = signatures()
        print(f"Testing {binary} on {platform.system()}", flush=True)
        env = {**os.environ, "XDG_CONFIG_HOME": str(root / "prefs")}
        if args.large_detail:
            env["LUMAVIEW_TEST_DETAIL"] = str(root / "large/8192x5462.jpg")
        if args.frames:
            args.frames.mkdir(parents=True, exist_ok=True)
            env["LUMAVIEW_FRAME_DIR"] = str(args.frames.resolve())
        command = [binary, "--native-session", album]
        if args.windows_dialogs:
            from windows_dialogs import check_dialogs
            result = check_dialogs(command, root, env, album / "图 2 #.avif")
        else:
            result = subprocess.run(command, cwd=root, timeout=180,
                                    capture_output=True, encoding="utf-8", errors="replace",
                                    env=env)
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
            if platform.system() in ("Darwin", "Windows") and not all(
                    f"Verified 8192 JPEG {kind} strip" in result.stdout for kind in ("fit", "detail")):
                raise SystemExit("Missing fine line measurements")
        if signatures() != initial:
            raise SystemExit("Source files were changed by the viewer")
        print(f"Verified all {len(initial)} original files after the native session.")


if __name__ == "__main__":
    main()
