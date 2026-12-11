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
"""The gate brings the Terminal console in front from what the serial log
says, pressing Ctrl+` only while the street is in front."""

import os
import unittest

from nonos_city_gate.console import SHELL, STEP, STREET, in_front, steps, to_console
from nonos_city_gate.stages import Stopped


class Serial:
    """A serial log the Terminal answers into: each Ctrl+` ends one step."""

    def __init__(self, log, answers):
        self.log, self.answers = log, list(answers)

    def text(self):
        return self.log

    def wait(self, ready, every, tries, what):
        if not ready(self.log):
            raise Stopped(f"{what} did not come")


class Qmp:
    def __init__(self, serial):
        self.serial, self.keys = serial, []

    def key(self, chord, wait):
        self.keys.append(chord)
        if self.serial.answers:
            self.serial.log += self.serial.answers.pop(0) + "\n"


class Console(unittest.TestCase):
    def test_a_fresh_terminal_has_the_street_in_front(self):
        self.assertEqual(in_front(""), "street")
        self.assertEqual(in_front(SHELL + "\n"), "shell")
        self.assertEqual(in_front(SHELL + "\n" + STREET + "\n"), "street")
        self.assertEqual(steps(SHELL + "\n" + STREET + "\n"), 2)

    def test_one_step_brings_the_console_from_the_street(self):
        serial = Serial("[NONOS] boot\n", [SHELL])
        qmp = Qmp(serial)
        to_console(qmp, serial)
        self.assertEqual(qmp.keys, [STEP])

    def test_a_console_already_in_front_takes_no_key(self):
        serial = Serial(SHELL + "\n", [])
        qmp = Qmp(serial)
        to_console(qmp, serial)
        self.assertEqual(qmp.keys, [])

    def test_a_step_that_never_ends_stops_the_gate(self):
        serial = Serial("", [])
        with self.assertRaises(Stopped):
            to_console(Qmp(serial), serial)

    def test_the_street_twice_stops_the_gate(self):
        serial = Serial("", [STREET, STREET])
        qmp = Qmp(serial)
        with self.assertRaises(Stopped):
            to_console(qmp, serial)
        self.assertEqual(qmp.keys, [STEP, STEP])

    def test_every_path_that_types_into_the_terminal_steps_into_its_console(self):
        here = os.path.dirname(os.path.abspath(__file__))
        for name in ("run.py", "showcase_desk.py"):
            with open(os.path.join(here, name)) as f:
                src = f.read()
            chord = src.index("key(TERMINAL_CHORD")
            self.assertIn("to_console(", src[chord:chord + 200], name)


if __name__ == "__main__":
    unittest.main()
