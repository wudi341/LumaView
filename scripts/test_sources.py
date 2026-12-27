"""Negative controls for the offline registry verification."""
import hashlib
import io
from pathlib import Path
import tarfile
import tempfile
import unittest

from verify_sources import verify_archive


class CacheChecks(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name).resolve()
        self.source = self.root / "example-1.0.0"
        self.source.mkdir()
        self.manifest = self.source / "Cargo.toml"
        self.manifest.write_bytes(b"[package]\n")
        self.archive = self.root / "example-1.0.0.crate"
        self.pack()

    def pack(self, extra=None):
        with tarfile.open(self.archive, "w:gz") as archive:
            archive.add(self.manifest, arcname=f"{self.source.name}/Cargo.toml")
            if extra:
                member = tarfile.TarInfo(extra)
                member.size = 1
                archive.addfile(member, io.BytesIO(b"x"))
        self.checksum = hashlib.sha256(self.archive.read_bytes()).hexdigest()

    def test_both_archive_and_extracted_inputs_are_checked(self):
        (self.source / ".cargo-ok").write_text("ok")
        self.assertEqual(verify_archive(self.source, self.archive, self.checksum), (1, 10))
        with self.assertRaisesRegex(ValueError, "checksum"):
            verify_archive(self.source, self.archive, "0" * 64)
        self.manifest.write_bytes(b"[changed]\n")
        with self.assertRaisesRegex(ValueError, "content"):
            verify_archive(self.source, self.archive, self.checksum)

    def test_unlisted_sources_and_ambiguous_archive_entries_are_rejected(self):
        (self.source / "build.rs").write_bytes(b"")
        with self.assertRaisesRegex(ValueError, "Unexpected cached file"):
            verify_archive(self.source, self.archive, self.checksum)
        for name in ["../example", "/absolute", "other-1.0.0/Cargo.toml",
                     "example-1.0.0/../example", "example-1.0.0/Cargo.toml"]:
            self.pack(name)
            with self.assertRaisesRegex(ValueError, "member"):
                verify_archive(self.source, self.archive, self.checksum)
