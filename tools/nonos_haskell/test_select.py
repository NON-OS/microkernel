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
"""select.py, setup.py and text.py: each entry of the four all.T files is a
run line or a skip line with its reason, in the order of the files; the
pinned list of the suite is the one select.py makes of the rules of a fake
tree, and a setup part no rule knows is a skip."""

import os
import tempfile
import unittest

from nonos_haskell import select, setup
from nonos_haskell.fake_tree import tree

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


class Select(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.tree = tree(self.dir.name)

    def tearDown(self):
        self.dir.cleanup()

    def test_each_entry_is_a_run_or_a_skip_with_its_reason(self):
        got = {n: (flags, why) for n, flags, why in select.choose(self.tree)}
        self.assertEqual(got["numeric/should_run/arith001.hs"], ("", None))
        self.assertEqual(got["numeric/should_run/arith002.hs"], ("-O", None))
        self.assertEqual(got["array/should_run/arr001.hs"], ("-O2", None))
        self.assertIn("exit code 1", got["numeric/should_run/exits.hs"][1])
        self.assertIn("arguments", got["numeric/should_run/args.hs"][1])
        self.assertIn("no .stdout", got["numeric/should_run/nostdout.hs"][1])
        self.assertIn("-package ghc", got["numeric/should_run/cmd.hs"][1])
        self.assertIn("not one line", got["concurrent/should_run/multi.hs"][1])
        self.assertIn("ghci_script", got["concurrent/should_run/ghcion.hs"][1])
        self.assertIn("imports Helper", got["codeGen/should_run/cgmod.hs"][1])

    def test_the_list_keeps_the_order_of_the_files(self):
        listed = select.written(self.tree)
        self.assertTrue(listed.startswith(select.HEAD))
        self.assertEqual(select.runs(listed), [
            "numeric/should_run/arith001.hs", "numeric/should_run/arith002.hs",
            "array/should_run/arr001.hs", "concurrent/should_run/conc001.hs",
            "codeGen/should_run/cg001.hs"])

    def test_a_name_listed_twice_is_refused(self):
        with open(os.path.join(self.tree, "testsuite/tests/array/should_run/all.T"), "a") as f:
            f.write("test('arr001', normal, compile_and_run, [''])\n")
        with self.assertRaisesRegex(SystemExit, "twice"):
            select.choose(self.tree)

    def test_the_pinned_list_is_well_formed(self):
        with open(os.path.join(ROOT, "userland/nonos_haskell/suite/cases.txt"), encoding="utf-8") as f:
            listed = f.read()
        self.assertTrue(listed.startswith(select.HEAD))
        body = listed[len(select.HEAD):].splitlines()
        for line in body:
            kind, name = line.split(" ")[:2]
            self.assertIn(kind, ("run", "skip"), line)
            self.assertTrue(name.endswith(".hs") and name.split("/should_run/")[0] + "/should_run"
                            in select.DIRS, line)
            self.assertLessEqual(len(line) - len(f"{kind} {name} "), select.WHY_MAX, line)
        runs = select.runs(listed)
        self.assertEqual(len(runs), len(set(runs)))
        self.assertGreater(len(runs), 100)


class Setup(unittest.TestCase):
    def test_parts_split_at_top_level_commas(self):
        self.assertEqual(setup.parts("[a, f(b, c), [d, e]]"), ["a", "f(b, c)", "[d, e]"])
        self.assertEqual(setup.parts("normal"), ["normal"])

    def test_other_platforms_and_ways_leave_the_run_as_it_is(self):
        for s in ("normal", "[js_broken(22261), omit_ghci]", "when(arch('i386'), extra_hc_opts('-msse2'))",
                  "[only_threaded_ways, when(fast(), skip)]", "unless(wordsize(64), skip)"):
            self.assertIsNone(setup.why_not(s), s)

    def test_a_part_that_changes_the_run_is_a_skip(self):
        self.assertIn("exit code 3", setup.why_not("[normal, exit_code(3)]"))
        self.assertIn("broken", setup.why_not("expect_broken(1)"))
        self.assertIn("threaded way", setup.why_not("only_ways(['normal'])"))
        self.assertIn("32-bit", setup.why_not("unless(wordsize(32), skip)"))
        self.assertIn("two capabilities", setup.why_not("only_ways(concurrent_ways)"))
        self.assertIn("not one the runner reads", setup.why_not("compile_timeout_multiplier(2)"))


if __name__ == "__main__":
    unittest.main()
