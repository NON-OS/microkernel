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
"""pack.py: the carried files are the case list select.py makes and one
reference for each run line, empty where the test has none, in the pack
format of ruby-test; a list that is not the one of the tree, or a name the
runner would not write, is refused."""

import io
import os
import struct
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout

from nonos_ocaml import pack, select
from nonos_ocaml.fake_tree import tree
from nonos_ruby.pack import MAGIC


class Pack(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.tree = tree(os.path.join(self.dir.name, "tree"))
        self.suite = os.path.join(self.dir.name, "suite")
        os.makedirs(self.suite)
        with open(os.path.join(self.suite, "cases.txt"), "w", encoding="utf-8") as f:
            f.write(select.written(self.tree))

    def tearDown(self):
        self.dir.cleanup()

    def test_one_reference_for_each_run_line(self):
        files = dict(pack.carried(self.tree, self.suite))
        self.assertEqual(files.pop("cases.txt").decode(), select.written(self.tree))
        self.assertEqual(files, {"basic/arrays.reference": b"a\n", "basic/flagged.reference": b"",
                                 "basic-more/tbuffer.reference": b"", "parallel/join.reference": b""})

    def test_a_list_that_is_not_the_one_of_the_tree_is_refused(self):
        with open(os.path.join(self.suite, "cases.txt"), "a", encoding="utf-8") as f:
            f.write("run basic/helper.ml\n")
        with self.assertRaisesRegex(pack.Refused, "not the list"):
            pack.carried(self.tree, self.suite)

    def test_the_pack_is_name_and_data_pairs_after_the_magic(self):
        data = pack.pack([("a/b.reference", b"xy"), ("cases.txt", b"")])
        want = MAGIC + struct.pack("<I", 13) + b"a/b.reference" + struct.pack("<I", 2) + b"xy"
        want += struct.pack("<I", 9) + b"cases.txt" + struct.pack("<I", 0) + struct.pack("<I", 0)
        self.assertEqual(data, want)

    def test_a_name_the_runner_would_not_write_is_refused(self):
        for name in ("/abs", "a/../b", ""):
            with self.assertRaises(pack.Refused):
                pack.pack([(name, b"")])

    def test_main_writes_the_pack_or_says_why_not(self):
        out = os.path.join(self.dir.name, "ocaml-test.pack")
        said = io.StringIO()
        with redirect_stdout(said), redirect_stderr(said):
            self.assertEqual(pack.main([out, "--tree", self.tree, "--suite", self.suite]), 0)
            self.assertEqual(pack.main([out, "--tree", self.tree, "--suite", self.dir.name]), 1)
        with open(out, "rb") as f:
            self.assertTrue(f.read().startswith(MAGIC))
        self.assertIn("5 files to", said.getvalue())
        self.assertIn("cases.txt", said.getvalue().splitlines()[1])


if __name__ == "__main__":
    unittest.main()
