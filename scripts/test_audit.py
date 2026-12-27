"""Small, independent privacy checks. No credentials or live user data."""
from pathlib import Path
import unittest
from audit_history import CHUNK, inspect, unsafe_identity


class HistoryTests(unittest.TestCase):
    def setUp(self):
        self.user = b"Sample <" + b"12+sample" + b"@users.noreply.github.com> 100 +0000"
        self.address = b"person" + b"@" + b"example.org"
        self.other = b"Sample <" + self.address + b"> 100 +0000"

    def test_both_identities_and_message_are_checked(self):
        def commit(author, committer, body=b"message"):
            return b"author " + author + b"\ncommitter " + committer + b"\n\n" + body
        self.assertIsNone(inspect(b"commit", commit(self.user, self.user)))
        self.assertTrue(inspect(b"commit", commit(self.other, self.user)))
        self.assertTrue(inspect(b"commit", commit(self.user, self.other)))
        self.assertTrue(inspect(b"commit", commit(self.user, self.user, self.address)))

    def test_tag_tree_and_text(self):
        self.assertIsNone(inspect(b"tag", b"tagger " + self.user + b"\n\nbeta"))
        self.assertTrue(inspect(b"tag", b"tagger " + self.other + b"\n\nbeta"))
        tree = b"100644 " + self.address + b".txt\0" + bytes(20)
        self.assertEqual(inspect(b"tree", tree), "unreviewed email address in path")
        self.assertTrue(inspect(b"blob", self.address))
        self.assertTrue(inspect(b"blob", b"version https://git-lfs.github.com/spec/v1\n"))

    def test_noreply_lookalike_is_rejected(self):
        self.assertTrue(unsafe_identity(self.user.replace(b"github.com", b"github.com.example.org")))
        self.assertTrue(unsafe_identity(b"missing email"))
        self.assertFalse(unsafe_identity(self.user))

    def test_staged_identity_cannot_embed_an_address_in_the_display_name(self):
        for address in (self.address, self.address.replace(b"@", b"%40")):
            self.assertTrue(unsafe_identity(address + b" " + self.user))

    def test_encoded_addresses_across_object_types_and_chunk_boundaries(self):
        for separator in (b"%40", b"&#64;", b"&#x40;", b"&commat;", "＠".encode(),
                          rb"\x40", rb"\u0040", rb"\U00000040"):
            payload = self.address.replace(b"@", separator)
            for kind in (b"blob", b"path", b"ref"):
                self.assertTrue(inspect(kind, payload), (separator, kind))
            self.assertTrue(inspect(b"blob", b" " * (CHUNK - 7) + payload))
            self.assertTrue(inspect(b"blob", b"\0".join(bytes([c]) for c in payload)))
        escaped = b"".join(b"%%%02X" % c for c in self.address)
        self.assertTrue(inspect(b"blob", escaped))
        self.assertTrue(inspect(b"tag", b"tagger " + self.user + b"\n\n" + escaped))
        self.assertIsNone(inspect(b"blob", b"Use &#64; in text. Example: foo%40localhost."))
        self.assertIsNone(inspect(b"blob", self.user.replace(b"@", b"%40")))

    def test_tree_handles_binary_ids_and_rejects_unexamined_submodules(self):
        for width in (20, 32):
            oid = self.address.ljust(width, b"\0")
            entries = b"40000 assets\0" + oid + b"100755 tool\0" + oid
            self.assertIsNone(inspect(b"tree", entries, width))
            self.assertTrue(inspect(b"tree", entries[:-1], width))
            self.assertTrue(inspect(b"tree", entries + b"160000 sub\0" + oid, width))
            self.assertTrue(inspect(b"tree", entries + b"100644 " + self.address + b"\0" + oid, width))

    def test_nul_bytes_do_not_mask_metadata(self):
        for encoding in ("ascii", "utf-16-le", "utf-16-be", "utf-32-le", "utf-32-be"):
            data = b"\x00Exif\x00" + self.address.decode().encode(encoding)
            self.assertTrue(inspect(b"blob", data), encoding)
        self.assertIsNone(inspect(b"blob", bytes(range(256))))
        self.assertIsNone(inspect(b"blob", b"a" * 100_000 + b"@localhost"))

    def test_exact_review_does_not_exempt_new_metadata(self):
        root = Path(__file__).resolve().parents[1]
        for name in ("docs/screenshots/viewer.png", "packaging/notices/seahash.txt"):
            path = root / name
            # The audit reads Git blob bytes. Match those in CRLF checkouts.
            original = path.read_text(encoding="utf-8").encode() if path.suffix == ".txt" else path.read_bytes()
            self.assertIsNone(inspect(b"blob", original))
            self.assertTrue(inspect(b"blob", original + b"\x00" + self.address))


if __name__ == "__main__":
    unittest.main()
