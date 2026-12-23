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
"""The verdict of the one-core City run, held on serial logs written here."""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from one_core import judge  # noqa: E402

GOOD = (
    "[APP] City: first frame at 1916x994\n"
    "[CITY-FT] 16 agents, recorded log: frames=600 total_ms=9000 paint_fps=21.4 at 1916x994 heap_used_kb=1\n"
    "[CITY-FT] 16 agents, recorded log: frames=900 total_ms=12000 paint_fps=19.8 at 1916x994 heap_used_kb=1\n"
    "[WIN-CLOSE] City closed: pid 41 window 3\n"
)


class Judge(unittest.TestCase):
    def test_a_whole_run_passes_with_its_last_paint_rate(self):
        self.assertEqual(judge(GOOD), "CITY-ONE-CORE: PASS paint_fps=19.8 at 1916x994")

    def test_a_city_that_never_drew_fails(self):
        self.assertIn("FAIL '[APP] City: first frame at' was not printed", judge(GOOD.split("\n", 1)[1]))

    def test_a_city_that_never_closed_fails(self):
        self.assertTrue(judge(GOOD.replace("[WIN-CLOSE]", "[WIN]")).startswith("CITY-ONE-CORE: FAIL"))

    def test_a_panic_fails_a_run_that_otherwise_passes(self):
        self.assertIn("'[PANIC]' was printed", judge(GOOD + "[PANIC] at x.rs:1\n"))

    def test_no_frame_line_fails(self):
        self.assertTrue(judge(GOOD.replace("paint_fps=", "fps=")).startswith("CITY-ONE-CORE: FAIL"))


if __name__ == "__main__":
    unittest.main()
