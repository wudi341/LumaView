"""Offline guards for the opt-in release comparison."""
from contextlib import redirect_stdout
from io import StringIO
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import bench_beta_native as bench


class PublishedComparisonTests(unittest.TestCase):
    def test_calibration_uses_the_majority_geometry_without_reading_durations(self):
        first = dict(device="unspecified", scale=1., viewport_pixels="980x653")
        other = dict(first, viewport_pixels="980x656")

        def select(rows):
            return bench.calibrate({"samples": {"8192x5462": rows}})

        self.assertEqual(select([other, first, first]), first)
        self.assertEqual(select([first, other, other]), other)
        for rows in ([first], [first, other, dict(first, viewport_pixels="980x654")],
                     [first, first, dict(first, device="new")], [first, first, dict(first, scale=2.)],
                     [first, first, dict(first, viewport_pixels="981x653")]):
            with self.subTest(rows=rows), self.assertRaises(ValueError):
                select(rows)

    def test_mac_launch_sequence_keeps_positions_and_both_heights(self):
        target = dict(viewport_pixels="980x653", device="unspecified", scale=1.)
        data = dict(system="Darwin", calibration=target, settle_seconds=4, other_launch_viewports=[])
        builds = []

        def visit(key):
            builds.append(key)
            if len(builds) == 2:
                return dict(target, viewport_pixels="980x656", frame_ms=1.)
            return dict(target, frame_ms=600.)

        with patch.object(bench.time, "sleep") as wait, redirect_stdout(StringIO()):
            samples = bench.matched_series(data, "1920x1080.jpg", bench.order(4), visit, launch=True)
        self.assertEqual(len(samples), 16)
        self.assertTrue(all(row["frame_ms"] == 600. for row in samples))
        expected = bench.order(4)
        expected.insert(1, "B")
        self.assertEqual(builds, expected)
        self.assertEqual(wait.call_count, 17)
        self.assertEqual(data["other_launch_viewports"][0]["trial"]["frame_ms"], 1.)
        with self.assertRaisesRegex(ValueError, "scale"), patch.object(bench.time, "sleep"):
            bench.matched_series(data, "8K", ["A"], lambda _: dict(target, scale=2.), launch=True)

    def test_incomplete_comparisons_are_separate_and_still_fail(self):
        def fail(*args, evidence):
            evidence["other_launch_viewports"] = [{"position": 1}]
            raise ValueError("incompatible viewport")

        with tempfile.TemporaryDirectory() as tmp:
            output = Path(tmp) / "comparison.json"
            argv = ["bench", "run", "beta", "--binary", __file__, "--startup", "startup", "--output", str(output)]
            with patch("sys.argv", argv), patch.object(bench, "compare", fail), self.assertRaises(ValueError):
                bench.main()
            self.assertFalse(output.exists())
            partial = output.with_suffix(".incomplete.json")
            self.assertEqual(json.loads(partial.read_text())["other_launch_viewports"], [{"position": 1}])
            with self.assertRaises(FileExistsError):
                bench.write_observations(partial, {})

    def galleries(self, changes, altered=False, *, mac=False, repeats=()):
        order = bench.order(2)
        calibration = dict(viewport_pixels="980x656", device="unspecified", scale=1.)
        report = dict(gallery_order=order, system="Darwin" if mac else "Windows", calibration=calibration,
                      other_viewports=[], settle_seconds=4 if mac else 0)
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
                patch.object(bench, "album_digest", return_value="dense"), \
                patch.object(bench.time, "sleep") as wait, redirect_stdout(StringIO()):
            bench.measure_galleries({"A": "a", "B": "b"}, None, "small", "mixed", "large", "dense", report)
        expected = [(k.lower(), "small", 0) for k in ["A", "B", *order]]
        expected.extend((k.lower(), "large", 100) for k in order)
        for index in repeats:
            expected.insert(index, expected[index])
        self.assertEqual(observed, expected)
        self.assertEqual(wait.call_count, len(expected) if mac else 0)
        self.assertEqual(report["calibration"]["viewport_pixels"], "980x656")
        return report

    def test_first_mac_gallery_is_retained_outside_balanced_blocks(self):
        report = self.galleries({0: {"viewport_pixels": "980x653"}, 2: {"samples_ms": [901.]}}, mac=True)
        self.assertEqual(report["gallery_warmups"]["A"]["viewport_pixels"], "980x653")
        self.assertEqual(report["gallery_warmups"]["B"]["samples_ms"], [2.])
        self.assertEqual(report["trials"][0]["samples_ms"], [901.])
        self.assertEqual(report["dense_trials"][0]["samples_ms"], [11.])
        self.assertEqual(len(report["trials"]), 8)
        self.assertEqual(len(report["dense_trials"]), 8)

    def test_non_mac_viewport_change_invalidates_the_comparison(self):
        for i in (2, 9, 10, 17):
            with self.subTest(position=i), self.assertRaisesRegex(ValueError, "viewport"):
                self.galleries({i: {"viewport_pixels": "980x653"}})

    def test_mac_repeats_only_mismatched_slots_and_keeps_every_observation(self):
        changes = {3: dict(viewport_pixels="980x653", samples_ms=[1.]),
                   4: dict(samples_ms=[500.]), 12: dict(viewport_pixels="980x654", samples_ms=[900.])}
        report = self.galleries(changes, mac=True, repeats=(3, 12))
        other = report["other_viewports"]
        self.assertEqual([(r["group"], r["position"], r["build"]) for r in other],
                         [("trials", 1, "B"), ("dense_trials", 1, "B")])
        self.assertEqual([r["trial"]["samples_ms"] for r in other], [[1.], [900.]])
        self.assertEqual(report["trials"][1]["samples_ms"], [500.])
        self.assertTrue(all(r["viewport_pixels"] == "980x656" for r in report["trials"] + report["dense_trials"]))

    def test_mac_has_finite_limits_and_never_retries_device_or_width_changes(self):
        for indices in ([2, 3, 4], [2, 4, 6, 8, 10, 12, 14]):
            with self.subTest(indices=indices), self.assertRaisesRegex(ValueError, "viewport"):
                self.galleries({i: dict(viewport_pixels="980x654") for i in indices}, mac=True)
        with self.assertRaisesRegex(ValueError, "viewport"):
            self.galleries({2: dict(viewport_pixels="981x656")}, mac=True)
        with self.assertRaisesRegex(ValueError, "device"):
            self.galleries({2: dict(viewport_pixels="980x654", dpi_scale=2.)}, mac=True)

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
