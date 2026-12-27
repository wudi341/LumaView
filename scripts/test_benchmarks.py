"""Test recognition of native verification results, including failure cases."""
import unittest

from bench_gallery_native import verify_markers


class ReadbackTests(unittest.TestCase):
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
