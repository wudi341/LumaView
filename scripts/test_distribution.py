"""Regression checks for the distribution configuration. No GUI or network needed."""
import io
import os
from pathlib import Path
import plistlib
import stat
import tempfile
import subprocess
import sys
import unittest
from unittest.mock import patch
import zipfile

from check_build import ROOT, check_notices, check_report, package_version, TARGETS
import notices
from release_assets import (REPOSITORY, REPOSITORY_ID, check_manifest, check_member_path, read_zip,
                            run_checks, sha, validate_jobs, validate_run)
from tool_env import CREDENTIAL_KEYS, run_local


class DistributionTests(unittest.TestCase):
    def test_local_children_do_not_inherit_credential_variables(self):
        # Use sentinel values only and never print environment contents.
        variables = dict.fromkeys(CREDENTIAL_KEYS, "sentinel")
        variables["LUMAVIEW_TEST_SENTINEL"] = "kept"
        child = (
            "import os, sys; "
            "sys.exit(int(any(k in os.environ for k in sys.argv[1:]) or "
            "os.environ.get('LUMAVIEW_TEST_SENTINEL') != 'kept'))"
        )
        with patch.dict(os.environ, variables):
            run_local(subprocess.check_call, [sys.executable, "-c", child, *CREDENTIAL_KEYS])

    def test_only_verified_main_pushes_qualify(self):
        revision = "a" * 40
        repo = {"full_name": REPOSITORY, "id": REPOSITORY_ID}
        run = {"repository": repo, "head_repository": repo, "head_branch": "main",
               "event": "push", "head_sha": revision, "status": "completed",
               "conclusion": "success", "path": ".github/workflows/native.yml"}
        validate_run(run, revision)
        for change in ({"conclusion": "failure"}, {"status": "in_progress"},
                       {"event": "pull_request"}, {"head_branch": "other"},
                       {"head_repository": {**repo, "id": 0}}, {"head_sha": "b" * 40},
                       {"path": ".github/workflows/audit.yml"}):
            with self.assertRaises(ValueError):
                validate_run({**run, **change}, revision)

    def test_checksums_are_exact_and_complete(self):
        files = {"first": b"first", "second": b"second"}
        a, b = [f"{sha(content)}  {name}\n".encode("ascii") for name, content in files.items()]
        check_manifest(a + b, files)
        for invalid in (a, b, a + b + b, b + a[:1] + b"0" * 63 + b"  first\n",
                        (a + b).replace(b"first", b"../first")):
            with self.assertRaises(ValueError):
                check_manifest(invalid, files)

    def test_a_green_workflow_cannot_hide_skipped_platform_checks(self):
        run = {"id": 101, "head_sha": "b" * 40}
        step = {"name": "install test", "conclusion": "success"}
        job = {"name": "win", "run_id": 101, "head_sha": run["head_sha"],
               "status": "completed", "conclusion": "success", "steps": [step]}
        checks = {"win": {"install test"}}
        validate_jobs(run, [job], checks)
        for invalid in ([], [job, job], [{**job, "conclusion": "skipped"}],
                        [{**job, "steps": [{**step, "conclusion": "skipped"}]}],
                        [{**job, "run_id": 102}], [{**job, "head_sha": "c" * 40}]):
            with self.assertRaises(ValueError):
                validate_jobs(run, invalid, checks)

    def test_audit_must_match_the_desktop_push(self):
        repo = {"full_name": REPOSITORY, "id": REPOSITORY_ID}
        run = {"id": 101, "repository": repo, "head_repository": repo,
               "head_sha": "b" * 40, "event": "push", "head_branch": "main",
               "status": "completed", "conclusion": "success", "path": ".github/workflows/native.yml"}
        audit = {**run, "id": 103, "path": ".github/workflows/audit.yml"}
        for reviews in ([], [{**audit, "head_sha": "f" * 40}], [run],
                        [audit, {**audit, "id": 104, "conclusion": "failure"}]):
            with patch("release_assets.api", side_effect=[{"jobs": []}, {"workflow_runs": reviews}]), \
                    patch("release_assets.validate_jobs"), self.assertRaises(ValueError):
                run_checks(run, run["head_sha"])

    def test_archive_members_must_be_ordinary_and_relative(self):
        def package(name, mode):
            buf = io.BytesIO()
            with zipfile.ZipFile(buf, "w") as archive:
                info = zipfile.ZipInfo(name)
                info.create_system = 3
                info.external_attr = mode << 16
                archive.writestr(info, b"file")
            return buf.getvalue()

        regular = stat.S_IFREG | 0o755
        self.assertEqual(read_zip(package("bin/app", regular), executable="bin/app"), {"bin/app": b"file"})
        for mode in (stat.S_IFLNK | 0o777, stat.S_IFREG | 0o644):
            with self.assertRaises(ValueError):
                read_zip(package("bin/app", mode), executable="bin/app")
        # Windows zipfile normalizes separators when creating a ZipInfo.
        for name in ("../app", "/app", "folder/../app", "C:/app", r"folder\app"):
            with self.assertRaises(ValueError):
                check_member_path(name)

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
                       "repository": None, "source": notices.CRATES_IO,
                       "manifest_path": str(Path(folder) / "Cargo.toml")}
            with self.assertRaisesRegex(ValueError, "Missing upstream notice"):
                notices.render([package], "test", io.StringIO())
            path = Path(folder) / "LICENSE"
            path.touch()
            with self.assertRaisesRegex(ValueError, "Empty"):
                notices.render([package], "test", io.StringIO())
            path.write_text("terms", encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "source distribution"):
                notices.render([{**package, "license": "MPL-2.0"}], "test", io.StringIO())
            for source in (None, "git+https://example.invalid/library"):
                with self.assertRaisesRegex(ValueError, "Review"):
                    notices.render([{**package, "source": source}], "test", io.StringIO())

    def test_local_adapters_are_identified_by_source_and_version(self):
        for (name, version), directory in notices.LOCAL.items():
            path = ROOT / directory / "Cargo.toml"
            package = {"name": name, "version": version, "license": "MIT", "license_file": None,
                       "repository": None, "manifest_path": str(path), "source": None}
            out = io.StringIO()
            notices.render([package], "test", out)
            text = out.getvalue()
            self.assertIn(f"LumaView source tree: {directory}", text)
            self.assertIn("Permission is hereby granted", text)
            self.assertNotIn(str(ROOT), text)
            self.assertNotIn(f"crates.io/crates/{name}/{version}", text)
            for change in ({"manifest_path": ROOT / "Cargo.toml"}, {"version": "0.0.1"}):
                with self.assertRaises(ValueError):
                    notices.local_source({**package, **change})

    def test_linux_notices_must_identify_the_single_reviewed_transport(self):
        text = "\n".join([
            "LumaView · Third-party notices · x86_64-unknown-linux-gnu",
            "option-ext 0.2.0 MPL-2.0", "MPL-2.0 source", "pub trait OptionExt",
            "heifer-av1-dec 1", "gpui 0.3.0 Apache-2.0", "Unicode-3.0",
            "The FreeType Project", "blur.xml", "GNU LESSER GENERAL PUBLIC LICENSE",
            "The AccessKit Authors", "ashpd 0.14.3 MIT", "zbus 6.9.0 MIT",
            *[f"LumaView source tree: {path}" for path in notices.LOCAL.values()],
        ])
        check_notices(text, "Linux")
        for invalid in (text + "\nzbus 5.19.0 MIT", text.replace("zbus 6.9.0", "zbus 6.8.0"),
                        text.replace("zbus 6.9.0 MIT", ""), text.replace("LumaView source tree", "")):
            with self.assertRaises(ValueError):
                check_notices(invalid, "Linux")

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
