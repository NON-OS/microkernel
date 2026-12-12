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
"""pack.py: the pack holds cases.txt and the expected output of each run
line, the 64-bit one where the test has it; a list that is not the one
select.py makes of the tree is refused."""

import io
import os
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout

from nonos_haskell import pack, select
from nonos_haskell.fake_tree import tree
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

    def test_one_expected_output_for_each_run_line(self):
        files = dict(pack.carried(self.tree, self.suite))
        self.assertTrue(files.pop("cases.txt").endswith("cases.txt"))
        self.assertEqual(sorted(files), [
            "array/should_run/arr001.stdout", "codeGen/should_run/cg001.stdout",
            "concurrent/should_run/conc001.stdout", "numeric/should_run/arith001.stdout",
            "numeric/should_run/arith002.stdout"])
        self.assertTrue(files["numeric/should_run/arith002.stdout"].endswith(".stdout-ws-64"))

    def test_a_list_that_is_not_the_one_of_the_tree_is_refused(self):
        with open(os.path.join(self.suite, "cases.txt"), "a", encoding="utf-8") as f:
            f.write("run codeGen/should_run/cgmod.hs\n")
        with self.assertRaisesRegex(pack.Refused, "not the list"):
            pack.carried(self.tree, self.suite)

    def test_main_writes_the_pack_or_says_why_not(self):
        out = os.path.join(self.dir.name, "haskell-test.pack")
        said = io.StringIO()
        with redirect_stdout(said), redirect_stderr(said):
            self.assertEqual(pack.main([out, "--tree", self.tree, "--suite", self.suite]), 0)
            self.assertEqual(pack.main([out, "--tree", self.tree, "--suite", self.dir.name]), 1)
        with open(out, "rb") as f:
            self.assertTrue(f.read().startswith(MAGIC))
        self.assertIn("6 files to", said.getvalue())

    def test_cases_writes_the_list_of_the_tree(self):
        out = os.path.join(self.dir.name, "cases.txt")
        with redirect_stdout(io.StringIO()):
            self.assertEqual(pack.main([out, "--tree", self.tree, "--suite", self.suite, "--cases"]), 0)
        with open(out, encoding="utf-8") as f:
            self.assertEqual(f.read(), select.written(self.tree))


if __name__ == "__main__":
    unittest.main()
