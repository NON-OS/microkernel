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
the comparison counts equal screens and those only one terminal reached.

    python3 -m unittest benchmarks/terminal-vttest/test_compare.py"""

import os
import sys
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


if __name__ == "__main__":
    unittest.main()
