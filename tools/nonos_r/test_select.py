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
"""select.py and sets.py: the case list is held to the sets of a release
tree, and refuses an unknown line, a file listed twice or left out, a rule
other than the one make gives, a run line for a file that must be a skip
and a run line with no file; the list userland/nonos_r carries gives every
file left out and every file that starts a program the reason select.py
names."""

import os
import tempfile
import unittest

from nonos_r import select, sets

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
FILES = {
    "test-src-strict-1": ["s1.R"], "test-src-sloppy-a": ["s2.R"], "test-src-dt": ["dt.R"],
    "test-src-reg-1": ["r1.R"] + sorted(select.STARTS), "test-src-reg-enc": ["enc.R"],
    "test-src-reg3": ["r3.R"], "test-src-isas": ["isas-tests.R"], "test-src-primitive": ["p.R"],
    "test-src-random": ["rnd.R"], "test-src-tz": ["tz.R"], "test-src-cond": ["c.R"],
    "test-src-regexp": ["re.R"],
}


def tree(d):
    """A release tree with the sets of FILES and each file in tests/, isas
    as its .Rin."""
    tests = os.path.join(d, "tests")
    os.makedirs(tests)
    with open(os.path.join(tests, "Makefile.common"), "w", encoding="utf-8") as f:
        for var, names in FILES.items():
            f.write(f"{var} = \\\n\t{' '.join(names)}\n")
    open(os.path.join(tests, "Makefile.in"), "w").close()
    for names in FILES.values():
        for n in names:
            n = "isas-tests.Rin" if n == "isas-tests.R" else n
            open(os.path.join(tests, n), "w").close()
    return d


def good():
    rule = dict(sets.SETS)
    lines = []
    for var, names in FILES.items():
        env = "r2" if var in sets.R2_SETS else "c"
        lines += [f"skip {n} {select.STARTS[n]}" if n in select.STARTS else f"run {n} {rule[var]} {env}"
                  for n in names]
    return "\n".join(lines + [f"skip {n} {why}" for n, why in sets.LEFT_OUT.items()]) + "\n"


class Select(unittest.TestCase):
    def test_a_list_that_holds_to_the_sets(self):
        with tempfile.TemporaryDirectory() as d:
            runs = select.check(tree(d), good())
        self.assertEqual(len(runs), 12)
        self.assertIn(("enc.R", "note", "r2"), runs)

    def refused(self, text, why):
        with tempfile.TemporaryDirectory() as d:
            with self.assertRaisesRegex(SystemExit, why):
                select.check(tree(d), text)

    def test_an_unknown_line_is_refused(self):
        self.refused(good() + "walk s1.R\n", "not a run or skip line")
        self.refused(good().replace("run s1.R diff c", "run s1.R strict c"), "not a run or skip line")

    def test_a_file_twice_left_out_or_with_another_rule_is_refused(self):
        self.refused(good() + "run s1.R diff c\n", "listed twice")
        self.refused(good().replace("run s1.R diff c\n", ""), "leaves out s1.R")
        self.refused(good().replace("run s1.R diff c", "run s1.R note c"), "runs as diff c")
        self.refused(good() + "run other.R diff c\n", "in no set")

    def test_a_file_that_starts_a_program_or_is_left_out_is_a_skip(self):
        name = sorted(select.STARTS)[0]
        self.refused(good().replace(f"skip {name} {select.STARTS[name]}", f"run {name} diff c"),
                     "a skip line, not a run line")
        self.refused(good().replace(select.STARTS[name], "another reason"), "must give")

    def test_a_run_line_with_no_file_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            os.remove(os.path.join(tree(d), "tests", "s1.R"))
            with self.assertRaisesRegex(SystemExit, "no tests/s1.R"):
                select.check(d, good())

    def test_the_carried_list_gives_each_reason_select_names(self):
        path = os.path.join(ROOT, "userland", "nonos_r", "suite", "cases.txt")
        with open(path, encoding="utf-8") as f:
            parsed = {n: why for kind, n, why in select.parse(f.read()) if kind == "skip"}
        for name, why in list(sets.LEFT_OUT.items()) + list(select.STARTS.items()):
            self.assertEqual(parsed.get(name), why, name)


if __name__ == "__main__":
    unittest.main()
