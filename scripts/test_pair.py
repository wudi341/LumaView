"""Regression checks for the paired measurement controls, with no desktop required."""
import tempfile
import unittest
from pathlib import Path

from bench_pair_x11 import album_digest, browse, check_programs, digest, launch, order, stats


class ComparisonTests(unittest.TestCase):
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
