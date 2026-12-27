"""Regression checks for the distribution configuration. No GUI or network needed."""
import io
from pathlib import Path
import plistlib
import tempfile
import unittest

from check_build import ROOT, check_report, package_version, TARGETS
import notices


class DistributionTests(unittest.TestCase):
    def test_reports_reject_mislabelled_or_instrumented_builds(self):
        for system, (os_name, arch, _) in TARGETS.items():
            report = (f"LumaView {package_version()}\nos={os_name}\narch={arch}\n"
                      "heic=false\nnative-session=false\nruntime-shaders=false\n")
            check_report(report, system)
            for wrong in (report.replace("heic=false", "heic=true"),
                          report.replace("session=false", "session=true"),
                          report.replace(arch, "unknown"),
                          report.replace(package_version(), "0.0.0"), report + "unexpected=true"):
                with self.assertRaises(ValueError):
                    check_report(wrong, system)

    def test_unreviewed_license_is_a_packaging_error(self):
        with tempfile.TemporaryDirectory() as folder:
            package = {"name": "unknown", "version": "1", "license": "MIT", "license_file": None,
                       "repository": None, "manifest_path": str(Path(folder) / "Cargo.toml")}
            with self.assertRaisesRegex(ValueError, "Missing upstream notice"):
                notices.render([package], "test", io.StringIO())
            path = Path(folder) / "LICENSE"
            path.touch()
            with self.assertRaisesRegex(ValueError, "Empty"):
                notices.render([package], "test", io.StringIO())
            path.write_text("terms", encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "source distribution"):
                notices.render([{**package, "license": "MPL-2.0"}], "test", io.StringIO())

    def test_non_runtime_edges_are_excluded(self):
        def edge(name, *kinds):
            return {"pkg": name, "dep_kinds": [{"kind": k} for k in kinds]}

        packages = [{"name": key, "id": key, "version": "1"} for key in "abcde"]
        nodes = [{"id": "a", "deps": [edge("b", None), edge("c", "dev"), edge("d", "build")]},
                 {"id": "b", "deps": [edge("e", "build", None)]},
                 {"id": "e", "deps": [edge("b", None)]}]
        rows = notices.dependencies({"packages": packages, "resolve": {"root": "a", "nodes": nodes}})
        self.assertEqual([p["name"] for p in rows], ["b", "e"])

    def test_open_with_entries_match_packaged_codecs(self):
        bundle = plistlib.loads((ROOT / "packaging/macos/Info.plist").read_bytes())
        types = bundle["CFBundleDocumentTypes"][0]
        expected = set("jpg jpeg jfif jpe png apng webp bmp gif tif tiff ico avif svg".split())
        self.assertEqual(set(types["CFBundleTypeExtensions"]), expected)
        setup = (ROOT / "packaging/windows/setup.iss").read_text(encoding="utf-8")
        registered = {line.split("Classes\\.", 1)[1].split("\\", 1)[0] for line in setup.splitlines()
                      if "Classes\\." in line and "OpenWithProgids" in line}
        self.assertEqual(registered, expected)
        linux = (ROOT / "packaging/linux/io.github.wudi341.LumaView.desktop").read_text(encoding="utf-8")
        self.assertIn("image/avif;", linux)
        for value in ("heic", "heif"):
            self.assertNotIn("public." + value, types["LSItemContentTypes"])
            self.assertNotIn("image/" + value, linux)


if __name__ == "__main__":
    unittest.main()
