#!/usr/bin/env python3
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
"""A mismatch keeps both copies of each differing artifact and the report
between them (repro_kept.py)."""

import io
import os
import stat
import sys
import tarfile
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from repro_kept import keep  # noqa: E402

VERDICTS = {
    "artifacts": 2,
    "manifests/linux-x86_64.json": {"against": "manifests/linux-aarch64.json",
                                    "config_identical": True, "differs": ["linux/nano"]},
}


def tar(path, files):
    with tarfile.open(path, "w") as t:
        for name, data in files.items():
            info = tarfile.TarInfo("./" + name)
            info.size = len(data)
            t.addfile(info, io.BytesIO(data))


class Kept(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.files = os.path.join(self.dir.name, "files")
        os.makedirs(self.files)
        self.out = os.path.join(self.dir.name, "kept")
        self.tool = os.path.join(self.dir.name, "diffoscope")
        with open(self.tool, "w", encoding="utf-8") as f:
            f.write("#!/bin/sh\nshift 3\necho \"between $1 and $2\"\nexit 1\n")
        os.chmod(self.tool, os.stat(self.tool).st_mode | stat.S_IXUSR)

    def tearDown(self):
        self.dir.cleanup()

    def test_both_copies_and_the_report_are_kept(self):
        tar(os.path.join(self.files, "linux-x86_64.tar"), {"linux/nano": b"x86", "a/b": b"1"})
        tar(os.path.join(self.files, "linux-aarch64.tar"), {"linux/nano": b"arm", "a/b": b"1"})
        self.assertEqual(keep(VERDICTS, self.files, self.out, self.tool), ["linux/nano"])
        here = os.path.join(self.out, "linux/nano")
        for m, data in (("linux-x86_64", b"x86"), ("linux-aarch64", b"arm")):
            with open(os.path.join(here, m, "linux/nano"), "rb") as f:
                self.assertEqual(f.read(), data)
        with open(os.path.join(here, "diffoscope-linux-x86_64-linux-aarch64.txt"), "rb") as f:
            self.assertIn(b"between", f.read())
        self.assertFalse(os.path.exists(os.path.join(self.out, "a")))

    def test_a_file_a_machine_lacks_is_said(self):
        tar(os.path.join(self.files, "linux-x86_64.tar"), {"linux/nano": b"x86"})
        self.assertEqual(keep(VERDICTS, self.files, self.out, self.tool), [])
        with open(os.path.join(self.out, "linux/nano", "missing.txt"), encoding="utf-8") as f:
            self.assertEqual(f.read(), "linux-aarch64: no linux/nano in linux-aarch64.tar\n")


if __name__ == "__main__":
    unittest.main()
