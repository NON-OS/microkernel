# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""PV3: a large binary named on the command line is read, one found by a
walk is passed over, so a capture handed to the scan is never skipped."""

import argparse
import contextlib
import io
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from nonos_privacy import identifying, identifying_files  # noqa: E402


def pv3(*argv):
    ap = argparse.ArgumentParser()
    identifying.add(ap.add_subparsers())
    args = ap.parse_args(["pv3", *argv, "--no-local-hostname"])
    out = io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
        code = args.func(args)
    return code, out.getvalue()


class NamedFiles(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        self.cap = Path(self.dir.name) / "egress.pcap"
        self.cap.write_bytes(b"\x00" * 64 + b"\nTZ=Europe/Berlin\n" + b"\x00" * 64)

    def test_a_named_large_binary_is_read(self):
        with mock.patch.object(identifying_files, "BINARY_LIMIT", 16):
            code, out = pv3(str(self.cap))
        self.assertEqual(code, 1, out)
        self.assertIn("in 1 files (0 binaries", out)

    def test_a_walked_large_binary_is_passed_over(self):
        with mock.patch.object(identifying_files, "BINARY_LIMIT", 16):
            code, out = pv3(self.dir.name)
        self.assertEqual(code, 0, out)
        self.assertIn("in 0 files (1 binaries", out)


if __name__ == "__main__":
    unittest.main()
