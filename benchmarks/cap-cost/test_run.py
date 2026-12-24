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
"""What run.py reads from the two binaries and how it tells the change: a
line of the other build or a run with no figure is refused, and the change
is told between the fastest runs and between the medians.

    python3 -m unittest benchmarks/cap-cost/test_run.py"""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import run  # noqa: E402


class Read(unittest.TestCase):
    def test_a_run_gives_each_case_its_p50(self):
        text = "after a b: p50=12 p90=14 n=100000 host\nafter c: p50=3 p90=4 n=100000 host\n"
        self.assertEqual(run.parse(text, "after"), {"a b": 12, "c": 3})

    def test_a_line_of_the_other_build_is_refused(self):
        with self.assertRaises(ValueError):
            run.parse("before a: p50=1 p90=1 n=1 host\n", "after")

    def test_a_panic_line_is_refused(self):
        with self.assertRaises(ValueError):
            run.parse("after a: p50=1 p90=1 n=1 host\nthread 'main' panicked\n", "after")

    def test_a_run_with_no_figure_is_refused(self):
        with self.assertRaises(ValueError):
            run.parse("", "before")


class Change(unittest.TestCase):
    def test_the_change_is_between_the_medians(self):
        rows = run.table({"x": [10, 50, 12]}, {"x": [15, 13, 14]})
        self.assertEqual(rows[2], "| x | 10 / 12 | 13 / 14 | +3 ns (+30%) | +2 ns (+17%) |")

    def test_a_case_with_no_before_figure_is_refused(self):
        with self.assertRaises(ValueError):
            run.table({}, {"x": [1]})


if __name__ == "__main__":
    unittest.main()
