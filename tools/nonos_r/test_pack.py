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
"""pack.py: the pack is in the format of tools/nonos_ruby/pack.py and
carries the case list, every regular file of tests/ and, for NONOS, the
R_HOME parts r-test reads (library, etc, share and the files of doc)
without the parts it never reads; a run file missing from the tree, a
link and an R_HOME without a part refuse it."""

import contextlib
import io
import os
import struct
import tempfile
import unittest

from nonos_r import pack
from nonos_ruby.carry import Refused
from nonos_ruby.pack import MAGIC


def write(path, text=""):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)


def names(blob):
    """The names of a pack, in order."""
    out, at = [], len(MAGIC)
    while True:
        (n,) = struct.unpack_from("<I", blob, at)
        if n == 0:
            return out
        out.append(blob[at + 4:at + 4 + n].decode())
        at += 4 + n
        (size,) = struct.unpack_from("<I", blob, at)
        at += 4 + size


class Pack(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.mkdtemp()
        self.addCleanup(lambda: __import__("shutil").rmtree(self.d))
        self.tree, self.home = os.path.join(self.d, "tree"), os.path.join(self.d, "home")
        self.cases = os.path.join(self.d, "cases.txt")
        write(self.cases, "run a.R diff c\nskip b.R a reason\n")
        write(os.path.join(self.tree, "tests", "a.R"), "1\n")
        write(os.path.join(self.tree, "tests", "a.Rout.save"), "> 1\n")
        for part in ("library/base/R/base", "library/base/html/x.html", "etc/Renviron", "share/R/x.R",
                     "share/zoneinfo/UTC"):
            write(os.path.join(self.home, part))
        write(os.path.join(self.home, "doc", "COPYING"), "GPL\n")

    def test_the_files_of_nonos_in_the_format_of_the_ruby_pack(self):
        out = os.path.join(self.d, "r-test.pack")
        with contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(pack.main([out, "--tree", self.tree, "--cases", self.cases, "--home", self.home]), 0)
        with open(out, "rb") as f:
            blob = f.read()
        self.assertTrue(blob.startswith(MAGIC))
        self.assertEqual(names(blob), [
            "cases.txt", "tests/a.R", "tests/a.Rout.save", "R/library/base/R/base",
            "R/etc/Renviron", "R/share/R/x.R", "R/share/zoneinfo/UTC", "R/doc/COPYING"])

    def test_the_host_run_carries_no_r_home(self):
        got = [n for n, _ in pack.carried(self.tree, self.cases)]
        self.assertEqual(got, ["cases.txt", "tests/a.R", "tests/a.Rout.save"])

    def test_a_missing_run_file_a_link_or_a_missing_part_is_refused(self):
        os.symlink("/etc/passwd", os.path.join(self.home, "etc", "link"))
        with self.assertRaisesRegex(Refused, "not a regular file"):
            pack.carried(self.tree, self.cases, self.home)
        os.remove(os.path.join(self.home, "etc", "link"))
        os.rename(os.path.join(self.home, "share", "zoneinfo"), os.path.join(self.d, "zoneinfo"))
        with self.assertRaisesRegex(Refused, "no share/zoneinfo/UTC"):
            pack.carried(self.tree, self.cases, self.home)
        os.rename(os.path.join(self.home, "share"), os.path.join(self.d, "share"))
        with self.assertRaisesRegex(Refused, "no share"):
            pack.carried(self.tree, self.cases, self.home)
        os.remove(os.path.join(self.tree, "tests", "a.R"))
        with self.assertRaisesRegex(Refused, "no tests/a.R"):
            pack.carried(self.tree, self.cases)


if __name__ == "__main__":
    unittest.main()
