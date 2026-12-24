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
"""The output parsing and the table of the decoder speed run, with no build."""

import unittest
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from run import order, parse, table  # noqa: E402


class Parse(unittest.TestCase):
    def test_reads_each_speed_line_even_after_the_test_name(self):
        out = "running 1 test\ntest decoder_speed ... SPEED png 81000000\nSPEED jpeg 88000000\nok\n"
        self.assertEqual(parse(out), {"png": 81000000, "jpeg": 88000000})

    def test_skips_lines_that_are_not_a_case_and_a_number(self):
        self.assertEqual(parse("SPEED png\nSPEED png many\nnoise\n"), {})


class Order(unittest.TestCase):
    def test_each_side_runs_first_in_turn(self):
        self.assertEqual([order(r)[0] for r in range(4)], ["before", "after", "before", "after"])
        self.assertTrue(all(sorted(order(r)) == ["after", "before"] for r in range(4)))


class Table(unittest.TestCase):
    def test_gives_the_median_of_the_rounds_and_the_change(self):
        rows = table({"png": [2_000_000, 1_000_000, 3_000_000]}, {"png": [2_200_000, 2_200_000, 9_000_000]})
        self.assertEqual(rows[2], "| png | 2.000 ms | 2.200 ms | +10.0% |")

    def test_names_a_case_one_side_lacks(self):
        rows = table({"png": [1]}, {"png": [1], "svg": [5]})
        self.assertIn("one side only", rows[3])


if __name__ == "__main__":
    unittest.main()
