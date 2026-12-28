"""Offline guards for the opt-in release comparison."""
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import bench_beta_native as bench


class PublishedComparisonTests(unittest.TestCase):
    def galleries(self, changes, altered=False):
        order = bench.order(2)
        report = dict(gallery_order=order)
        observed = []

        def visit(binary, root, album, delay, numbered=False):
            index = len(observed)
            observed.append((binary, album, delay))
            row = dict(files=bench.COUNT if numbered else 32, logical_processors=3,
                       dpi_scale=1., device="unspecified", viewport_pixels="980x656",
                       samples_ms=[index + 1.])
            return {**row, **changes.get(index, {})}

        with patch.object(bench, "navigate", visit), \
                patch.object(bench, "numbered_hashes", return_value="changed" if altered else "mixed"), \
                patch.object(bench, "album_digest", return_value="dense"):
            bench.measure_galleries({"A": "a", "B": "b"}, None, "small", "mixed", "large", "dense", report)
        self.assertEqual(observed, [(k.lower(), "small", 0) for k in ["A", "B", *order]]
                         + [(k.lower(), "large", 100) for k in order])
        return report

    def test_first_mac_gallery_is_retained_outside_balanced_blocks(self):
        report = self.galleries({0: {"viewport_pixels": "980x653"}, 2: {"samples_ms": [901.]}})
        self.assertEqual(report["gallery_warmups"]["A"]["viewport_pixels"], "980x653")
        self.assertEqual(report["gallery_warmups"]["B"]["samples_ms"], [2.])
        self.assertEqual(report["trials"][0]["samples_ms"], [901.])
        self.assertEqual(report["dense_trials"][0]["samples_ms"], [11.])
        self.assertEqual(len(report["trials"]), 8)
        self.assertEqual(len(report["dense_trials"]), 8)

    def test_any_timed_viewport_change_still_invalidates_the_comparison(self):
        for i in (2, 9, 10, 17):
            with self.subTest(position=i), self.assertRaisesRegex(ValueError, "viewport"):
                self.galleries({i: {"viewport_pixels": "980x653"}})

    def test_warmups_cannot_hide_changed_inputs_or_devices(self):
        for field, value in (("device", "other"), ("dpi_scale", 2.), ("logical_processors", 4)):
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, "device"):
                self.galleries({0: {field: value}})
        with self.assertRaisesRegex(ValueError, "album"):
            self.galleries({}, altered=True)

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
