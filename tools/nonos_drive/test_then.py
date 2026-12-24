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
"""`then:` reads from where the step before it began, so the line a key
brings about is met though it came while the key step still ran."""

import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "userland/capsule_install/e2e"))

from nonos_drive import step  # noqa: E402

class Then(unittest.TestCase):
    def setUp(self):
        self.dir = Path(tempfile.mkdtemp())
        self.serial = str(self.dir / "serial.log")
        Path(self.serial).write_text("")
        self.sleep = step.time.sleep
        step.time.sleep = lambda s: None

    def tearDown(self):
        step.time.sleep = self.sleep

    def test_a_line_said_during_the_step_before_is_met(self):
        step.run(None, "wait:0", self.dir, self.serial)
        Path(self.serial).write_text("[SETUP] screen 2 of 14: time zone\n")
        self.assertTrue(step.run(None, "then:screen 2 of 14:1", self.dir, self.serial))

    def test_a_line_said_before_the_step_before_is_not(self):
        Path(self.serial).write_text("[SETUP] screen 2 of 14: time zone\n")
        step.run(None, "wait:0", self.dir, self.serial)
        self.assertFalse(step.then(self.serial, step.BEGAN[self.serial], "screen 2 of 14", 0))

    def test_until_misses_what_then_meets(self):
        """The reason for then: until reads only what came after it began."""
        step.run(None, "wait:0", self.dir, self.serial)
        Path(self.serial).write_text("[SHELL] lock screen up\n")
        start = step.BEGAN[self.serial]
        self.assertFalse(step.until(self.serial, "lock screen up", 0))
        self.assertTrue(step.then(self.serial, start, "lock screen up", 0))

    def test_a_log_begun_again_is_read_from_its_start(self):
        Path(self.serial).write_text("x" * 100 + "\n")
        step.run(None, "wait:0", self.dir, self.serial)
        Path(self.serial).write_text("[SHELL] lock screen up\n")
        self.assertTrue(step.run(None, "then:lock screen up:1", self.dir, self.serial))


if __name__ == "__main__":
    unittest.main()
