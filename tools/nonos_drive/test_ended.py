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
"""A `then:` that waits for the end of a program is met by the status it names
and stops at any other: a program that ended does not end a second time."""

import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "userland/capsule_install/e2e"))

from nonos_drive import step  # noqa: E402


class Ended(unittest.TestCase):
    """A wait for the end of a program stops at its end, whatever its status."""

    WANTED = "[TERM-LANG] linux.nonos-image-rust: cargo ended with status 0"

    def found(self, text, wanted=WANTED):
        with tempfile.TemporaryDirectory() as tmp:
            serial = Path(tmp) / "serial.log"
            serial.write_text(text)
            clock = step.CLOCK
            step.CLOCK = Still()
            try:
                return step.then_at(str(serial), 0, wanted, 5400), step.CLOCK.slept
            finally:
                step.CLOCK = clock

    def test_another_status_ends_the_wait_at_once(self):
        self.assertEqual(self.found(self.WANTED[:-1] + "101\n"), (None, 0))

    def test_the_status_waited_for_is_found(self):
        found, slept = self.found(self.WANTED + "\n")
        self.assertEqual((found, slept), (len(self.WANTED), 0))

    def test_a_status_not_wholly_written_is_waited_for(self):
        wanted = self.WANTED[:-1] + "12"
        found, slept = self.found(wanted[:-1], wanted)
        self.assertIsNone(found)
        self.assertGreater(slept, 0)

    def test_the_end_of_another_program_is_no_end_of_this_one(self):
        found, slept = self.found("[TERM-LANG] linux.nonos-image-gcc: cc ended with status 1\n")
        self.assertIsNone(found)
        self.assertGreater(slept, 0)

    def test_a_line_that_is_no_end_is_waited_for(self):
        found, slept = self.found("[SETUP] screen 3 of 14: name\n", "[SETUP] screen 4 of 14: host")
        self.assertIsNone(found)
        self.assertGreater(slept, 0)


class Still:
    """A clock that only the sleeps of a wait move."""

    def __init__(self):
        self.slept = 0

    def time(self):
        return self.slept

    def sleep(self, secs):
        self.slept += max(secs, 60)


if __name__ == "__main__":
    unittest.main()
