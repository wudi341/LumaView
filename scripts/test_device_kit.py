"""Safety and failure paths for the offline device kit."""
import hashlib
from pathlib import Path
from subprocess import CompletedProcess
import tempfile
import unittest
from unittest.mock import patch
from zipfile import ZipFile

import device_kit as kit


class DeviceKitTests(unittest.TestCase):
    def test_windows_and_unix_svg_copies_match_without_changing_the_source(self):
        expected = (kit.ROOT / "assets/lumaview.svg").read_bytes().replace(b"\r\n", b"\n")
        self.assertIn(b"\n", expected)
        for contents in [expected, expected.replace(b"\n", b"\r\n")]:
            with tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                source = root / "original.svg"
                source.write_bytes(contents)
                self.assertEqual(kit.stage_svg(source, root).read_bytes(), expected)
                self.assertEqual(source.read_bytes(), contents)
                with self.assertRaises(FileExistsError):
                    kit.stage_svg(source, root)

    def test_readback_reports_the_uncompressed_image_manifest_and_documents(self):
        source = kit.ROOT / "tests/fixtures/rgb/tiles.png"
        name = "input/tiles.png"
        with tempfile.TemporaryDirectory() as tmp, patch.dict(
                kit.IMAGES, {name: (str(source), "64x48")}, clear=True), \
                patch.object(kit, "pictures", return_value={name: source}), patch("builtins.print") as output:
            with ZipFile(kit.package(Path(tmp), None)) as archive:
                for doc in ("README.md", "DEVICE-REPORT.md", "LICENSE", "SHA256SUMS.txt"):
                    data = archive.read(f"{kit.FOLDER}/{doc}")
                    output.assert_any_call(f"Kit member {doc} {hashlib.sha256(data).hexdigest()}")
                manifest = archive.read(f"{kit.FOLDER}/SHA256SUMS.txt")
                self.assertEqual(manifest, f"{kit.digest(source)}  {name}\n".encode("utf-8"))

    def test_only_relative_non_executable_images(self):
        self.assertEqual(len(kit.IMAGES), 22)
        self.assertEqual(len({name.casefold() for name in kit.IMAGES}), 22)
        for name, (source, size) in kit.IMAGES.items():
            with self.subTest(name=name):
                entry = kit.member(name)
                self.assertEqual(entry.filename, f"{kit.FOLDER}/{name}")
                self.assertEqual(entry.external_attr >> 16, 0o100644)
                self.assertEqual(len(name.split("/")), 2)
                self.assertNotRegex(name, r"[\\:\r\n]|\.\.")
                self.assertIn(Path(name).suffix, (".jpg", ".jpe", ".jfif", ".png", ".apng", ".webp",
                                                   ".gif", ".tiff", ".bmp", ".ico", ".svg", ".avif", ".heic"))
                self.assertEqual(size is None, name.endswith(".heic"))
                if not source.startswith("generated/"):
                    self.assertTrue((kit.ROOT / source).is_file())

    def test_only_one_correct_frame_is_accepted(self):
        marker = "LumaView frame ready | 4000x6000 | 50 ms | Emulated\n"
        for code, output in ((0, marker.replace("4000x6000", "6000x4000")),
                             (0, ""), (0, marker * 2), (1, marker)):
            with patch.object(kit.subprocess, "run", return_value=CompletedProcess([], code, output, "")), \
                    self.assertRaisesRegex(ValueError, "4000x6000"):
                kit.check_frame("viewer", Path("photo.tiff"), "4000x6000", None)

    def test_generic_load_failure_cannot_pass_as_disabled_heic(self):
        for result in (CompletedProcess([], 1, "", "Image failed to load"),
                       CompletedProcess([], 1, "LumaView frame ready", "HEIC decoding is not enabled")):
            with patch.object(kit.subprocess, "run", return_value=result), \
                    self.assertRaisesRegex(ValueError, "HEIC"):
                kit.check_frame("viewer", Path("photo.heic"), None, None)

    def test_existing_directory_is_rejected_before_generation(self):
        with tempfile.TemporaryDirectory() as tmp, patch("sys.argv", ["kit", "--output", tmp]), \
                patch.object(kit, "package") as generate, patch("sys.stderr"), self.assertRaises(SystemExit):
            kit.main()
        generate.assert_not_called()
