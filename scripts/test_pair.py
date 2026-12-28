"""Regression checks for the paired measurement controls, with no desktop required."""
import tempfile
import unittest
from pathlib import Path

from bench_gallery_native import numbered_digest, timing_by_resolution
from bench_pair_x11 import album_digest, browse, check_programs, cold_fixture, digest, launch, numbered, order, stats, summarize


class ComparisonTests(unittest.TestCase):
    def test_cold_tiff_chart_and_portrait_cannot_share_a_source(self):
        path = Path("photos")
        self.assertIsNone(cold_fixture(path, None, None))
        self.assertEqual(cold_fixture(path, "tiff", None), path / "4000x6000.tiff")
        self.assertEqual(cold_fixture(path, None, "tiff"), path / "large.tiff")
        self.assertEqual(cold_fixture(path, None, "png"), path / "large.png")

    def test_numbered_fingerprint_is_independent_of_directory_order(self):
        a, b = b"a" * 32, b"b" * 32
        expected = numbered_digest({"scene0.jpg": a, "scene1.jpg": b})
        self.assertEqual(numbered_digest({"scene1.jpg": b, "scene0.jpg": a}), expected)
        self.assertNotEqual(numbered_digest({"scene0.jpg": b, "scene1.jpg": a}), expected)

    def test_numbered_pairs_validate_direction_timing_and_every_wrap(self):
        pixels = [10, 12, 16, 85]
        steps = [[i, -i % 4, 1, 2, p] for i, p in enumerate(pixels, 1)]
        record = dict(files=4, verified_jpeg_hashes=4, reverse=True, prefetch=True,
                      window_pixels=[1960, 1360], step_timing=steps, cpu_s=.02,
                      timing_fields=["step", "index", "key_sent_ms", "title_ms", "pixels_ms"],
                      timing_ms=stats(pixels), by_resolution=timing_by_resolution(pixels, 4, reverse=True),
                      idle=dict(panel_events=2, next_events=1, after=dict(VmHWM=80, VmRSS=50)))
        numbered(record, 4, 2, True)
        pooled = summarize("numbered", [record, record])
        self.assertEqual(pooled["by_resolution"]["8192x5462"]["n"], 2)
        self.assertEqual(pooled["by_resolution"]["8192x5462"]["median_ms"], 85)
        self.assertEqual(pooled["cpu_ms_per_step"], 5)
        for change in (dict(reverse=False), dict(verified_jpeg_hashes=3),
                       dict(step_timing=steps[:-1]), dict(step_timing=[*steps[:-1], [4, 1, 1, 2, 85]]),
                       dict(step_timing=[*steps[:-1], [4, 0, 1, 90, 85]]), dict(by_resolution={}),
                       dict(idle={**record["idle"], "panel_events": 0})):
            with self.assertRaises(ValueError):
                numbered({**record, **change}, 4, 2, True)

    def test_order_balances_trial_positions_and_preserves_slow_samples(self):
        sequence = order(2)
        self.assertEqual("".join(sequence), "ABBABAAB")
        for i in range(4):
            self.assertEqual(set(sequence[i::4]), {"A", "B"})
        observed = stats([5] * 18 + [26, 500])
        self.assertEqual(observed, {"n": 20, "median": 5, "p95": 26, "maximum": 500})
        for bad in ([], [-1], [float("nan")], [float("inf")]):
            with self.assertRaises(ValueError):
                stats(bad)

    def test_program_and_album_must_remain_intact(self):
        with tempfile.TemporaryDirectory() as tmp:
            album = Path(tmp)
            paths = [album / f"photo{n}.jpg" for n in range(4)]
            for n, path in enumerate(paths):
                path.write_bytes(bytes([n]))
            before = album_digest(album)
            expected = {"A": digest(paths[1])}
            check_programs({"A": paths[1]}, expected)
            one, two = paths[1].read_bytes(), paths[2].read_bytes()
            paths[1].write_bytes(two)
            paths[2].write_bytes(one)
            self.assertNotEqual(before, album_digest(album))
            with self.assertRaises(ValueError):
                check_programs({"A": paths[1]}, expected)
            (album / "extra").touch()
            with self.assertRaises(ValueError):
                album_digest(album)

    def test_cold_and_reused_file_pages_are_verified_independently(self):
        def sample(pages):
            return {"map_ms": 1, "first_pixels_ms": 2,
                    "resident_and_total_pages": {"binary": [pages, 3], "jpeg": [pages, 2]}}

        data = {"cold_files_empty_shaders": [sample(0)], "cold_files_reused_shaders": [sample(0)],
                "reused_files_and_shaders": [sample(1)]}
        launch({"samples": data}, 1)
        for name in data:
            with self.subTest(name=name), self.assertRaises(ValueError):
                launch({"samples": {**data, name: [sample(int(not name.startswith("reused")))]}}, 1)
        data["cold_files_reused_shaders"][0]["resident_and_total_pages"]["jpeg"] = [1, 2]
        with self.assertRaises(ValueError):
            launch({"samples": data}, 1)

    def test_missing_damage_or_an_incorrect_last_selection_rejects_a_run(self):
        record = {"files": 32, "cache_mib": 64, "prefetch": True, "window_pixels": [980, 680],
                  "next_ms": {"n": 2, "samples": [26, 12]}, "damage_events": [2, 1],
                  "final_file": "photo28.jpg"}
        browse(record, 2, 1)
        for key, value in [("damage_events", [1, 0]), ("window_pixels", [1960, 1360]),
                           ("final_file", "photo27.jpg"), ("cache_mib", 128)]:
            with self.subTest(key=key), self.assertRaises(ValueError):
                browse({**record, key: value}, 2, 1)

    def test_cold_portrait_uses_its_own_page_counts_and_preserves_memory_peaks(self):
        modes = ["cold_files_empty_shaders", "cold_files_reused_shaders", "reused_files_and_shaders"]
        samples = {}
        for i, mode in enumerate(modes):
            pages = int(i == 2)
            samples[mode] = [dict(resident_and_total_pages={"binary": [pages, 5], "tiff": [pages, 2]},
                                  map_ms=50, first_pixels_ms=110, peak_to_first_pixels_mib=125)]
        record = dict(image_format="tiff", samples=samples)
        launch(record, 1, "tiff")
        peak = summarize("cold", [record])[modes[0]]["peak_to_first_pixels_mib"]
        self.assertEqual(peak["maximum"], 125)
        with self.assertRaises(ValueError):
            launch(record, 1, "webp")
        samples[modes[0]][0]["resident_and_total_pages"]["tiff"][0] = 1
        with self.assertRaises(ValueError):
            launch(record, 1, "tiff")
