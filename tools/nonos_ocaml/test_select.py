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
"""select.py: which tests are cases and why the others are left out, the
list it writes, and the committed list, whose names and reasons fit the
fields of the runner (userland/nonos_ocaml/suite/cases.h)."""

import os
import re
import tempfile
import unittest

from nonos_ocaml import select
from nonos_ocaml.fake_tree import tree

SUITE = os.path.join(os.path.dirname(__file__), "..", "..", "userland", "nonos_ocaml", "suite")


class Select(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.tree = tree(self.dir.name)

    def tearDown(self):
        self.dir.cleanup()

    def test_each_test_is_a_case_or_left_out_with_its_reason(self):
        got = dict(select.cases(self.tree))
        self.assertIsNone(got["basic/arrays.ml"])
        self.assertIsNone(got["basic/flagged.ml"])
        self.assertIsNone(got["basic-more/tbuffer.ml"])
        self.assertIsNone(got["parallel/join.ml"])
        self.assertEqual(got["basic/expect.ml"], "its test block asks for more than a run: `expect`")
        self.assertEqual(got["lib-sys/files.ml"], "opens files of its test directory, not carried")
        self.assertEqual(got["lib-sys/opaque.ml"], select.LEFT["lib-sys/opaque.ml"])
        self.assertNotIn("basic/helper.ml", got)

    def test_the_list_keeps_the_order_of_the_paths(self):
        lines = [l for l in select.written(self.tree).splitlines() if not l.startswith("#")]
        self.assertEqual(lines[0], "run basic/arrays.ml")
        self.assertTrue(lines[1].startswith("skip basic/expect.ml "))
        names = [l.split()[1] for l in lines]
        self.assertEqual(names, sorted(names, key=lambda n: (select.DIRS.index(n.split("/")[0]), n)))

    def test_each_need_is_seen(self):
        for text, why in (("Unix.sleep 1", "unix"), ("Sys.command \"ls\"", "process"),
                          ("Filename.temp_file \"a\" \"b\"", "files"), ("Sys.argv.(0)", "arguments"),
                          ("Stdlib.exit 0", "exit"), ("Sys.set_signal 1", "signal"),
                          ("__LOC__", "path"), ("Printexc.record_backtrace true", "backtrace")):
            self.assertIn(why, select.reason("basic/x.ml", "(* TEST *)\n" + text))
        self.assertIsNone(select.reason("basic/x.ml", "(* TEST *)\nlet () = at_exit ignore; exit 0\n"))

    def test_the_committed_list_fits_the_runner(self):
        with open(os.path.join(SUITE, "cases.txt"), encoding="utf-8") as f:
            lines = [l for l in f.read().splitlines() if l and not l.startswith("#")]
        runs = [l for l in lines if l.startswith("run ")]
        self.assertEqual(len(runs), 285)
        self.assertEqual(len(lines) - len(runs), 126)
        for line in lines:
            m = re.fullmatch(r"(run|skip) (\S+)(?: (.+))?", line)
            self.assertIsNotNone(m, line)
            self.assertLess(len(m.group(2)), 96, line)
            self.assertTrue(m.group(2).endswith(".ml"), line)
            self.assertEqual(m.group(1) == "skip", m.group(3) is not None, line)
            self.assertLess(len(m.group(3) or ""), 112, line)

    def test_every_reason_select_gives_fits_the_runner(self):
        longest_item = "its test block asks for more than a run: `" + "x" * 40 + "`"
        for why in [w for _, w in select.NEEDS] + list(select.LEFT.values()) + [longest_item]:
            self.assertLess(len(why), 112, why)


if __name__ == "__main__":
    unittest.main()
