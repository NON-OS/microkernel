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
"""checks.py and select.py: the CHECK lines of the default prefix are the
directives of a case and anything the runner does not match is a skip;
each executable test of a tree is a run line or a skip line with its
reason, and the pinned list is the one select.py makes of its tree."""

import os
import tempfile
import unittest

from nonos_swift import checks, runs, select
from nonos_swift.fake_tree import tree

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
CASES = os.path.join(ROOT, "userland", "nonos_swift", "suite", "cases.txt")


class Checks(unittest.TestCase):
    def test_directives(self):
        lines = ["f() // CHECK: a  b", "// CHECK-NEXT: c", "// CHECK-SAME: d", "// CHECK-EMPTY:",
                 "// CHECK-NOT: e", "// CHECK-LABEL: f", "// CHECK-IR: define", "// CHECK-IR-NEXT: g"]
        self.assertEqual(checks.checks(lines), ["C a b", "N c", "S d", "E", "X e", "C f"])

    def test_skips(self):
        for lines, why in (
            (["// CHECK-DAG: a"], "a CHECK-DAG line, which the runner does not match"),
            (["// CHECK-COUNT-2: a"], "a CHECK-COUNT-2 line, which the runner does not match"),
            (["// CHECK: a [[X:.*]]"], "a CHECK line with a pattern, which the runner does not match"),
            (["// CHECK:"], "a CHECK line the runner does not read"),
            (["// CHECK-EMPTY: a"], "a CHECK-EMPTY line the runner does not read"),
            (["// CHECK-NOT: a"], "no CHECK line its run is held to"),
            (["// CHECK-IR: a"], "no CHECK line its run is held to"),
        ):
            with self.subTest(lines=lines), self.assertRaises(runs.Skip) as e:
                checks.checks(lines)
            self.assertEqual(str(e.exception), why)


class Select(unittest.TestCase):
    def test_the_fake_tree(self):
        with tempfile.TemporaryDirectory() as d:
            got = dict(select.entries(tree(d)))
        self.assertEqual(sorted(n for n, w in got.items() if w is None),
                         ["a-simple.swift", "b-frontend.swift", "j-ir.swift", "k-unicode.swift",
                          "l-twice.swift#1", "l-twice.swift#2"])
        self.assertNotIn("i-compile-only.swift", got)
        self.assertEqual(got["c-mac.swift"], "it requires OS=macosx, which the build does not meet")
        self.assertEqual(got["g-exit.swift"], "it ends its process with exit")
        self.assertEqual(got["h-cdecl.swift"], "it defines a C symbol by name, which another case may define")
        self.assertEqual(got["e-module.swift"], "a flag the build does not take: -module-name")

    def test_a_list_not_made_of_the_tree_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            t = tree(d)
            text = select.text(t)
            select.check(t, text)
            for changed in (text.replace("run a-simple", "skip a-simple"), text + "run z.swift\n",
                            text.replace("run b-frontend.swift\n", "")):
                with self.assertRaises(SystemExit):
                    select.check(t, changed)

    def test_the_pinned_list_is_well_formed(self):
        with open(CASES, encoding="utf-8") as f:
            lines = [line for line in f.read().split("\n") if line and not line.startswith("#")]
        runs_, skips = [l for l in lines if l.startswith("run ")], [l for l in lines if l.startswith("skip ")]
        self.assertEqual((len(runs_), len(skips)), (75, 66))
        self.assertEqual(len(runs_) + len(skips), len(lines))
        names = [l.split(" ")[1] for l in lines]
        self.assertEqual(names, sorted(names))
        self.assertTrue(all(len(n) < 96 for n in names))


if __name__ == "__main__":
    unittest.main()
