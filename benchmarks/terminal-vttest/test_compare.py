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
"""The xterm side and the comparison without xterm: prints are matched to
the screens that printed, a print that never came leaves its screen out
instead of shifting the rest, a screen keeps the blank lines above it, and
the comparison counts equal screens and those only one terminal reached,
in a row for every test either reached, from the numbered screens alone.

    python3 -m unittest benchmarks/terminal-vttest/test_compare.py"""

import os
import random
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import compare  # noqa: E402
import xterm_ref  # noqa: E402


class Compare(unittest.TestCase):
    def test_a_missing_print_shifts_nothing(self):
        text = "\n\nfirst\f" + "second\f" + "third\f"
        order = [[1, 1, True], [7, 1, False], [7, 2, True], [8, 1, True]]
        got = xterm_ref.split_prints(text, order)
        self.assertEqual(got, {(1, 1): "\n\nfirst", (7, 2): "second", (8, 1): "third"})

    def test_a_print_cut_short_is_not_taken(self):
        self.assertEqual(xterm_ref.split_prints("only part", [[1, 1, True]]), {})

    def test_blanks_and_no_break_spaces_compare_equal(self):
        self.assertEqual(compare.norm("a\u00a0b   \n\n\n"), compare.norm("a b\n"))
        self.assertNotEqual(compare.norm("\na"), compare.norm("a"))

    def test_table_counts_equal_and_one_sided_screens(self):
        a = {(1, 1): "x", (1, 2): "y", (7, 1): "z"}
        b = {(1, 1): "x  ", (1, 2): "Y", (7, 2): "w"}
        table, differ = compare.compare(a, b)
        self.assertIn("| 1 | 2 | 1 | 0 | 0 |", table)
        self.assertIn("| 7 | 0 | 0 | 1 | 1 |", table)
        self.assertEqual(differ, ["t01-002"])

    def test_a_test_only_the_second_reached_has_its_row(self):
        table, _ = compare.compare({(1, 1): "x"}, {(1, 1): "x", (9, 1): "y"})
        self.assertIn("| 9 | 0 | 0 | 0 | 1 |", table)

    def test_only_numbered_screens_are_read(self):
        with tempfile.TemporaryDirectory() as d:
            for name in ("t01-001.txt", "t01-stop.txt", "t01-002.txt.png", "notes.txt"):
                with open(os.path.join(d, name), "w") as f:
                    f.write(name)
            self.assertEqual(compare.screens(d), {(1, 1): "t01-001.txt"})

    def test_random_screens_compare_by_their_cells(self):
        rng = random.Random(0)
        chars = "ab \u00a0\n\x1b|\u2500\ufffd"
        for _ in range(500):
            a = {(rng.randrange(1, 4), n): "".join(rng.choice(chars) for _ in range(rng.randrange(30)))
                 for n in range(rng.randrange(6))}
            padded = {k: v.replace("\n", "  \n").replace(" ", "\u00a0") + "\n\n" for k, v in a.items()}
            table, differ = compare.compare(a, padded)
            self.assertEqual(differ, [])
            b = {k: v for k, v in a.items() if rng.random() < 0.5}
            for row in compare.compare(a, b)[0].splitlines()[2:]:
                _, _, both, equal, _, second, _ = [c.strip() for c in row.split("|")]
                self.assertEqual((equal, second), (both, "0"))
            for k in a:
                once = compare.norm(a[k])
                self.assertEqual(compare.norm("\n".join(once)), once)

    def test_prints_never_outnumber_what_was_printed(self):
        rng = random.Random(1)
        for _ in range(500):
            order = [[1, n, rng.random() < 0.7] for n in range(rng.randrange(8))]
            text = "\f".join("p%d" % i for i in range(rng.randrange(8)))
            got = xterm_ref.split_prints(text, order)
            self.assertLessEqual(len(got), min(sum(p for *_, p in order), text.count("\f")))
            self.assertTrue(all(p for t, n, p in order if (t, n) in got))


if __name__ == "__main__":
    unittest.main()
