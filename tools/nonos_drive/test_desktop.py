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

"""desktop: passes only when the shell is up and the last lock line of the
whole log is the unlock, or there was never a lock; it fails saying the
lock screen is up, so a row never types into the passphrase field."""

import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "userland/capsule_install/e2e"))

from nonos_drive import batch, step  # noqa: E402

SHELL = "[INIT] spawned name=desktop_shell pid 9\n"
UP = "[SHELL] lock screen up\n"
OPEN = "[SHELL] lock screen: unlocked\n"


class Q:
    def cmd(self, *a, **k):
        return {"return": ""}


class State(unittest.TestCase):
    def test_states(self):
        self.assertEqual(step.desktop_state(""), "no desktop")
        self.assertEqual(step.desktop_state(UP), "no desktop")
        self.assertEqual(step.desktop_state(SHELL), "desktop")
        self.assertEqual(step.desktop_state(SHELL + UP), "locked")
        self.assertEqual(step.desktop_state(SHELL + UP + OPEN), "desktop")
        self.assertEqual(step.desktop_state(SHELL + UP + OPEN + "x" * 99 + UP), "locked",
                         "an idle lock after the unlock is a lock")


class Step(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.serial = Path(self.dir.name) / "serial.log"
        step.BEGAN.clear()

    def tearDown(self):
        self.dir.cleanup()

    def take(self, text, s="desktop:"):
        self.serial.write_text(text)
        return step.run(Q(), s, Path(self.dir.name), str(self.serial))

    def test_up_passes_and_locked_fails(self):
        self.assertTrue(self.take(SHELL + UP + OPEN))
        self.assertFalse(self.take(SHELL + UP + OPEN + UP))
        self.assertFalse(self.take(""))

    def test_a_rows_file_takes_it_with_or_without_seconds(self):
        rows = batch.parse("[r] r\ndesktop:\ndesktop:30\n")
        self.assertEqual(rows[0].steps, ["desktop:", "desktop:30"])
        with self.assertRaises(batch.RowsError):
            batch.parse("[r] r\ndesktop:soon\n")


if __name__ == "__main__":
    unittest.main()
