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
"""The figures of the gate from the City [CITY-FT] lines, as capsule_city
city/frametime.rs writes them."""

import os
import unittest

from nonos_city_gate.lines import readings, result

HERE = os.path.dirname(os.path.abspath(__file__))
FRAMETIME = os.path.join(HERE, "../../userland/capsule_city/src/city/frametime.rs")

LOG = """[NONOS] boot
[CITY-FT] 16 agents, recorded log: frames=60 total_ms=2860 paint_fps=20 at 1918x976
[NYM] directory: fetching
[CITY-FT] 16 agents, recorded log: frames=120 total_ms=5383 paint_fps=22 at 1918x976
[CITY-FT] 16 agents, recorded log: frames=4140 total_ms=176871 paint_fps=23 at 1918x976
"""


class Lines(unittest.TestCase):
    def test_the_format_is_the_one_the_city_writes(self):
        with open(FRAMETIME) as f:
            src = f.read()
        self.assertIn('"[CITY-FT] 16 agents, recorded log: frames={n} total_ms={total} paint_fps={fps} at {w}x{h}', src)

    def test_every_line_is_read_and_others_are_not(self):
        self.assertEqual(readings(LOG), [(60, 2860, "1918x976"), (120, 5383, "1918x976"), (4140, 176871, "1918x976")])

    def test_the_figures_are_the_difference_between_two_readings(self):
        r = result("1920x1080", (120, 5383, "1918x976"), (4140, 176871, "1918x976"), 300.0)
        self.assertEqual((r["paints"], r["ms"], r["window"]), (4020, 171488, "1918x976"))
        self.assertEqual((r["per_second"], r["shown_per_second"]), (23.4, 13.4))

    def test_no_paints_or_a_resized_window_is_refused(self):
        with self.assertRaises(ValueError):
            result("1920x1080", (120, 5383, "1918x976"), (120, 5383, "1918x976"), 300.0)
        with self.assertRaises(ValueError):
            result("1920x1080", (120, 5383, "1918x976"), (180, 7000, "958x488"), 30.0)


if __name__ == "__main__":
    unittest.main()
