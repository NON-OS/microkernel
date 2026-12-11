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
"""--motion off presses the key the City stills its decoration on, and waits
for the line the City says once a still frame is painted."""

import os
import unittest

from nonos_city_gate.motion import OFF, still

HERE = os.path.dirname(os.path.abspath(__file__))
LINES = os.path.join(HERE, "../../userland/capsule_city/src/city/look_lines.rs")
MODE = os.path.join(HERE, "../../userland/capsule_city/src/city/mode.rs")


class Guest:
    """A City whose serial line says `OFF` once Z is pressed."""

    def __init__(self, said=""):
        self.log, self.keys = said, []
        self.serial, self.qmp = self, self

    def text(self):
        return self.log

    def key(self, name, _wait):
        self.keys.append(name)
        if name == "z":
            self.log += "[CITY-MOTION] off at 1916x994\n"

    def wait(self, ready, _every, _tries, what):
        if not ready(self.log):
            raise RuntimeError(f"no {what}")


class Motion(unittest.TestCase):
    def test_the_key_and_the_line_are_the_ones_the_city_has(self):
        with open(MODE) as f:
            self.assertIn("(_, Some('z')) => Action::Still,", f.read())
        with open(LINES) as f:
            self.assertIn('"[CITY-MOTION] {} at {w}x{h}\\n", if moving { "on" } else { "off" }', f.read())
        self.assertEqual(OFF, "[CITY-MOTION] off")

    def test_z_is_pressed_once_and_the_still_line_waited_for(self):
        city = Guest("[CITY-MOTION] on at 1916x994\n")
        still(city)
        self.assertEqual(city.keys, ["z"])

    def test_a_city_already_still_is_left_as_it_is(self):
        city = Guest("[CITY-MOTION] off at 1916x994\n")
        still(city)
        self.assertEqual(city.keys, [])


if __name__ == "__main__":
    unittest.main()
