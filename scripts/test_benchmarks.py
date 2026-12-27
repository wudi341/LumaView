"""Test recognition of native verification results, including failure cases."""
from pathlib import Path
import tempfile
import unittest

from bench_gallery_native import numbered_hashes, retained_memory, verify_markers
from bench_macos_memory import totals


class ReadbackTests(unittest.TestCase):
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
