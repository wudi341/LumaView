"""Exercise disk-image failure handling without mounting a disk image."""
from contextlib import redirect_stderr, redirect_stdout
from io import StringIO
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import call, patch

import verify_dmg as dmg


def outcome(code=0, error=""):
    return subprocess.CompletedProcess(["hdiutil", "verify"], code, stdout="", stderr=error)


class VerifyDiskImage(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.image = Path(directory.name) / "图 1.dmg"
        self.image.write_bytes(b"verification input")

    def verify(self, responses):
        with patch.object(dmg.subprocess, "run", side_effect=responses) as self.run_command, \
                patch.object(dmg.time, "sleep") as self.wait, \
                redirect_stdout(StringIO()), redirect_stderr(StringIO()):
            dmg.verify(self.image)

    def test_first_success_does_not_wait(self):
        self.verify([outcome()])
        self.wait.assert_not_called()
        self.run_command.assert_called_once()
        command = self.run_command.call_args
        self.assertEqual(command.args[0], ["/usr/bin/hdiutil", "verify", str(self.image.resolve())])
        self.assertEqual(command.kwargs["env"]["LC_ALL"], "C")
        self.assertGreater(command.kwargs["timeout"], 0)

    def test_observed_busy_diagnostic_gets_a_bounded_retry(self):
        error = ('hdiutil: verify: unable to recognize "example.dmg" as a disk image. '
                 '(Resource temporarily unavailable)\nhdiutil: verify failed - Resource temporarily unavailable\n')
        self.verify([outcome(1, error), outcome(1, error), outcome()])
        self.assertEqual(self.wait.call_args_list, [call(1), call(2)])
        self.assertEqual(self.run_command.call_count, 3)
        with self.assertRaises(subprocess.CalledProcessError):
            self.verify([outcome(1, error)] * 4)
        self.assertEqual(self.wait.call_args_list, [call(1), call(2), call(4)])
        self.assertEqual(self.run_command.call_count, 4)

    def test_integrity_and_unrecognized_errors_stop_immediately(self):
        for result in [outcome(1, "hdiutil: verify failed - invalid checksum"),
                       outcome(1, "hdiutil: verify failed - invalid checksum\n" + dmg.BUSY),
                       outcome(1, "Resource temporarily unavailable"), outcome(2, dmg.BUSY)]:
            with self.subTest(stderr=result.stderr), self.assertRaises(subprocess.CalledProcessError):
                self.verify([result])
            self.wait.assert_not_called()
        with self.assertRaises(subprocess.TimeoutExpired):
            self.verify(subprocess.TimeoutExpired(["hdiutil"], 90))
        self.wait.assert_not_called()

    def test_changed_content_and_empty_files_cannot_pass(self):
        def changed(*args, **kwargs):
            self.image.write_bytes(b"replaced")
            return outcome()

        with self.assertRaisesRegex(ValueError, "changed"):
            self.verify(changed)
        self.image.write_bytes(b"")
        with self.assertRaisesRegex(ValueError, "non-empty"):
            self.verify([outcome()])
        self.run_command.assert_not_called()
