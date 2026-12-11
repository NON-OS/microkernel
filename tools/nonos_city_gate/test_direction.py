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
"""The art directions the gate boots are the City themes of the design system."""

import os
import re
import unittest

from nonos_city_gate.direction import DIRECTIONS, SHOTS, themed

HERE = os.path.dirname(os.path.abspath(__file__))
THEMES = os.path.join(HERE, "../../userland/toolkit/src/design/city_theme.rs")
LINES = os.path.join(HERE, "../../userland/capsule_city/src/city/look_lines.rs")
MODE = os.path.join(HERE, "../../userland/capsule_city/src/city/mode.rs")


class Directions(unittest.TestCase):
    def test_each_direction_is_a_theme_in_the_order_t_steps_them(self):
        with open(THEMES) as f:
            keys = re.findall(r'key: "([a-z-]+)"', f.read())
        self.assertEqual(tuple(keys), DIRECTIONS)

    def test_the_line_waited_for_is_the_one_the_city_says_and_t_steps(self):
        with open(LINES) as f:
            self.assertIn('"[CITY-THEME] {key} painted at {w}x{h}\\n"', f.read())
        with open(MODE) as f:
            self.assertIn("(_, Some('t')) => Action::Theme,", f.read())
        log = "[CITY-THEME] neon-noir painted at 1920x1080\n[CITY-THEME] phosphor painted at 1920x1080\n"
        self.assertEqual([themed(log, k) for k in DIRECTIONS], [0, 1, 1])

    def test_each_overview_and_a_street_frame_are_shot(self):
        self.assertEqual([n for n, _, _ in SHOTS], ["overview-ascii", "overview-neon", "overview-model", "street"])
        self.assertEqual([(l, k) for _, l, k in SHOTS], [("ascii", None), ("neon", None), ("model", None), ("ascii", "e")])


if __name__ == "__main__":
    unittest.main()
