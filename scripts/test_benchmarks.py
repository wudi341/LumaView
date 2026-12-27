"""Test recognition of native verification results, including failure cases."""
from pathlib import Path
import tempfile
import unittest

from bench_gallery_native import numbered_hashes, retained_memory, timing_by_resolution, verify_markers
from bench_linux_memory import child_counters, mapping_totals
from bench_macos_memory import totals
from bench_native import startup_times
from native_session import driver_digest, last_checkpoint


class StartupTests(unittest.TestCase):
    def test_boundaries_are_cumulative_and_older_reports_remain_readable(self):
        event = "LumaView startup | 1.0 | 20.0 | 68.5 ms"
        self.assertEqual(startup_times(event, 70), dict(platform_ms=1, launch_callback_ms=20, paint_ms=68.5))
        self.assertIsNone(startup_times("Older report", 70))
        for bad, frame in [(event, 65), (event, float("inf")), (event + "\n" + event, 80),
                           (event.replace("20.0", "0.5"), 70), (event.replace("20.0", "nan"), 70)]:
            with self.assertRaises(ValueError):
                startup_times(bad, frame)


class ReadbackTests(unittest.TestCase):
    def test_numbered_timing_includes_wrap_and_separates_sparse_large_files(self):
        times = list(range(1, 10_001))
        result = timing_by_resolution(times, 10_000)
        self.assertEqual({k: v["n"] for k, v in result.items()},
                         {"640x400": 9600, "1920x1080": 360, "3840x2160": 30, "8192x5462": 10})
        self.assertEqual(result["8192x5462"], dict(n=10, median_ms=5500, p95_ms=10_000, maximum_ms=10_000))
        self.assertEqual(result["3840x2160"]["maximum_ms"], 9750)
        self.assertEqual(times, list(range(1, 10_001)))

    def test_numbered_timing_handles_backwards_partial_and_repeated_laps(self):
        times = list(range(1, 54))
        self.assertEqual(timing_by_resolution(times, 26)["1920x1080"]["median_ms"], 38)
        reverse = timing_by_resolution(times, 26, reverse=True)
        self.assertEqual(reverse["1920x1080"]["median_ms"], 27)
        self.assertEqual(reverse["8192x5462"]["n"], 2)
        self.assertNotIn("8192x5462", timing_by_resolution(times[:5], 26))
        for invalid in ([], [float("nan")], [float("inf")], [-1]):
            with self.assertRaises(ValueError):
                timing_by_resolution(invalid, 26)

    def test_native_timeout_reports_only_the_last_completed_check(self):
        log = "Verified first frame\nVerified settings window\nunrelated diagnostic\n"
        for output in (log, log.encode("utf-8")):
            self.assertEqual(last_checkpoint(output), "Verified settings window")
        self.assertEqual(last_checkpoint(None), "No completed checks")
        self.assertEqual(last_checkpoint(b"partial output"), "No completed checks")

    def test_driver_identity_detects_a_same_length_replacement(self):
        with tempfile.TemporaryDirectory() as folder:
            program = Path(folder) / "test-program"
            program.write_bytes(b"first")
            before = driver_digest(program)
            program.write_bytes(b"other")
            self.assertNotEqual(before, driver_digest(program))

    def test_linux_breakdown_checks_parent_and_filters_fields(self):
        status = ("Name:\tviewer\nPPid:\t42\nVmRSS:\t  2192 kB\nRssAnon:\t  2048 kB\n"
                  "RssFile: 128 kB\nRssShmem: 16 kB\nVmSwap: 0 kB\nOther: 100 kB\n")
        self.assertEqual(child_counters(status, 42), {
            "VmRSS": 2192, "RssAnon": 2048, "RssFile": 128, "RssShmem": 16, "VmSwap": 0,
        })
        for other in (status.replace("42", "43"), "RssAnon: 2048 kB\n"):
            with self.assertRaises(RuntimeError):
                child_counters(other, 42)

    def test_linux_maps_keep_only_aggregate_resident_counters(self):
        header = "1000-2000 rw-p 00000000 00:00 0"
        maps = [f"{header}  [heap]\n", "Rss: 128 kB\n", "Pss: 75 kB\n",
                f"{header}   \n", "Size: 4096 kB\n", "Rss: 1024 kB\n",
                f"{header}\n", "Rss: 12 kB\n",
                f"{header} /some private path\n", "Rss: 5000 kB\n",
                f"{header} [stack]\n", "Rss: 75 kB\n"]
        self.assertEqual(mapping_totals(maps), {
            "heap_rss_kib": 128, "unnamed_rss_kib": 1036, "unnamed_at_least_1_mib": 1,
        })
        self.assertIsNone(mapping_totals([]))
        self.assertIsNone(mapping_totals([header, "Rss: 1 MB"]))

    def test_macos_map_only_keeps_known_aggregate_fields(self):
        data = ("Process: test [321]\nPath: /private/example\n"
                "Physical footprint: 128.5M\nPhysical footprint (peak): 1.25G\n"
                "VIRTUAL RESIDENT DIRTY SWAPPED\n"
                "MALLOC_SMALL 64M 12.25M 8M 0K\nMALLOC_LARGE 256M 512K 0K 0K\n"
                "Unknown file 5M 4M 0K 0K\nIOKit 8M 2M 0K 0K\n")
        self.assertEqual(totals(data), {
            "footprint_mib": 128.5, "peak_footprint_mib": 1280.,
            "selected_resident_mib": {"malloc": 12.75, "io_kit": 2.},
        })
        self.assertEqual(totals("REGION TYPE SIZE COUNT\nMALLOC 64M 8\n"), {})

    def test_cache_and_live_image_observations_are_separate(self):
        active = "LumaView retained | 100 | 64 | 64 | 3 | 72\n"
        idle = "LumaView retained | 0 | 16 | 64 | 1 | 16\n"
        report = retained_memory(active + idle, 100)
        self.assertEqual(report["image_memory"][0]["live_photo_bytes"], 72)
        self.assertEqual(report["image_memory_after_idle"]["cache_bytes"], 16)
        for bad in (active, idle, active + active + idle, active.replace("64", "65", 1) + idle):
            with self.assertRaises(RuntimeError):
                retained_memory(bad, 100)

    def test_numbered_inputs_must_be_complete_and_unchanged(self):
        source = Path(__file__).resolve().parents[1] / "tests/fixtures/jpeg/progressive.jpg"
        with tempfile.TemporaryDirectory() as tmp:
            album = Path(tmp)
            first, second = album / "scene0.jpg", album / "scene1.jpg"
            first.write_bytes(source.read_bytes())
            second.write_bytes(source.read_bytes())
            before = numbered_hashes(album)
            self.assertEqual(len(before), 2)
            second.write_bytes(second.read_bytes()[:-1])
            self.assertNotEqual(numbered_hashes(album), before)
            second.rename(album / "scene2.jpg")
            with self.assertRaises(ValueError):
                numbered_hashes(album)

    def test_requires_wrap_and_correct_readback_selection(self):
        order = [*range(26), 0]
        cpu = "".join(f"Verified texture scene {n}\n" for n in order)
        native = "".join(f"Verified native scene {n}\n" for n in (0, 1, 25, 0))
        self.assertEqual(verify_markers(cpu, 26, native=False),
                         {"texture_checks": 27, "native_checks": 0})
        self.assertEqual(verify_markers(cpu + native, 26, native=True),
                         {"texture_checks": 27, "native_checks": 4})
        for broken in (cpu, cpu + native + native, cpu.replace("scene 12", "scene 13") + native,
                       cpu.removesuffix("Verified texture scene 0\n") + native):
            with self.assertRaises(RuntimeError):
                verify_markers(broken, 26, native=True)
        with self.assertRaises(RuntimeError):
            verify_markers(cpu + native, 26, native=False)


if __name__ == "__main__":
    unittest.main()
