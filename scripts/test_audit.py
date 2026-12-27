"""Small, independent privacy checks. No credentials or live user data."""
import unittest
from audit_history import inspect, unsafe_identity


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
        self.assertTrue(inspect(b"tree", b"100644 " + self.address + b".txt\0"))
        self.assertTrue(inspect(b"blob", self.address))
        self.assertTrue(inspect(b"blob", b"version https://git-lfs.github.com/spec/v1\n"))

    def test_noreply_lookalike_is_rejected(self):
        self.assertTrue(unsafe_identity(self.user.replace(b"github.com", b"github.com.example.org")))
        self.assertTrue(unsafe_identity(b"missing email"))
        self.assertFalse(unsafe_identity(self.user))


if __name__ == "__main__":
    unittest.main()
