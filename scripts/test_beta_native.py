"""Offline guards for the opt-in release comparison."""
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import bench_beta_native as bench


class PublishedComparisonTests(unittest.TestCase):
    def test_manifest_is_fixed_across_checkout_line_endings(self):
        raw = bench.RECORD.read_bytes().replace(b"\r\n", b"\n")
        for system in ("Linux", "Darwin", "Windows"):
            name, asset, program = bench.reference(system)
            self.assertIn(bench.VERSION, name)
            self.assertTrue(name.endswith(bench.SUFFIX[system]))
            self.assertRegex(asset["sha256"], r"^[a-f\d]{64}$")
            self.assertRegex(program, r"^[a-f\d]{64}$")
            self.assertNotEqual(asset["sha256"], program)
        with tempfile.TemporaryDirectory() as tmp:
            test = Path(tmp) / "builds.json"
            with patch.object(bench, "RECORD", test):
                test.write_bytes(raw.replace(b"\n", b"\r\n"))
                bench.reference("Windows")
                test.write_bytes(raw + b" ")
                with self.assertRaises(ValueError):
                    bench.reference("Windows")

    def test_retargeting_blocks_download(self):
        with patch.object(bench.subprocess, "check_output", return_value="renamed tag"), \
                patch.object(bench.subprocess, "run") as download:
            with self.assertRaisesRegex(ValueError, "tag"):
                bench.fetch(Path("unused.zip"))
            download.assert_not_called()

    def test_unverified_archive_and_mismatched_candidate_never_run(self):
        with tempfile.TemporaryDirectory() as tmp, patch.object(bench.subprocess, "run") as invoke:
            root = Path(tmp)
            invalid = root / "wrong.zip"
            invalid.write_bytes(b"not the baseline")
            with self.assertRaisesRegex(ValueError, "package"):
                bench.unpack(invalid, root)
            profile = root / "startup.json"
            profile.write_text(json.dumps(dict(revision=None, system=bench.OS,
                                               machine=bench.platform.machine(), sha256="wrong")))
            with patch.dict(bench.os.environ, {}, clear=True), self.assertRaisesRegex(ValueError, "Candidate"):
                bench.compare(invalid, invalid, profile, root)
            invoke.assert_not_called()
