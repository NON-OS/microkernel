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
"""The project list, verdict reader and table at their edges: a typo
beside a good name is refused, not dropped; a line with more after
the bare verdict is no verdict, the reference verdict decides and never
the bare one, and the median of an even count is the upper middle value,
by the index rule of the kernel latency figures.

    python3 -m unittest benchmarks/agent-stacks/test_grade.py"""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import grade  # noqa: E402

AUTONOMY = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "autonomy")


class Edges(unittest.TestCase):
    def test_a_typo_beside_a_good_name_is_refused(self):
        with self.assertRaisesRegex(SystemExit, "no project 02-slugfy"):
            grade.projects(AUTONOMY, "01-roman-numerals,02-slugfy")

    def test_only_whole_verdict_lines_count(self):
        out = ("01-a reference passes bare fails, then timed out\n"
               "02-b reference fails bare passes\n")
        self.assertEqual(grade.verdicts(out), {"02-b": False})

    def test_the_median_of_two_is_the_upper(self):
        t = grade.table("goose", {"a": "1", "b": "1"}, {"a": True, "b": True}, {"a": 10.0, "b": 30.0})
        self.assertIn("Median seconds a project: 30 over 2 projects.", t)


if __name__ == "__main__":
    unittest.main()
