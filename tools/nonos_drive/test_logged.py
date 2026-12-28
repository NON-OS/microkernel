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

"""logged: reads the whole serial log of the boot, a line printed before
the step began included, where until: counts only what comes after it
begins; and a rows file takes the step."""

import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "userland/capsule_install/e2e"))

from nonos_drive import batch, step  # noqa: E402


class Q:
    def cmd(self, *a, **k):
        return {"return": ""}


class Logged(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.serial = Path(self.dir.name) / "serial.log"
        self.serial.write_text("[INIT] early line\n" + "x" * 4096 + "\n")
        step.BEGAN.clear()

    def tearDown(self):
        self.dir.cleanup()

    def test_a_line_printed_before_the_step_is_in_the_log(self):
        self.assertTrue(step.run(Q(), "logged:[INIT] early line", Path(self.dir.name), str(self.serial)))

    def test_until_does_not_see_that_line(self):
        self.assertFalse(step.run(Q(), "until:[INIT] early line:1", Path(self.dir.name), str(self.serial)))

    def test_a_line_never_printed_is_not_in_the_log(self):
        self.assertFalse(step.run(Q(), "logged:[INIT] never:0", Path(self.dir.name), str(self.serial)))

    def test_text_with_a_colon_and_seconds(self):
        self.assertTrue(step.run(Q(), "logged:x" * 1 + ":1", Path(self.dir.name), str(self.serial)))
        self.assertFalse(step.run(Q(), "logged:a:b:0", Path(self.dir.name), str(self.serial)))

    def test_a_rows_file_takes_it_and_refuses_it_bare(self):
        rows = batch.parse("[r] r\nlogged:[INIT] early line:5\n")
        self.assertEqual(rows[0].steps, ["logged:[INIT] early line:5"])
        with self.assertRaises(batch.RowsError):
            batch.parse("[r] r\nlogged:\n")

    def test_until_meets_what_the_key_before_it_brought_about(self):
        """A window drawn faster than the key step ends is not missed; a
        line said before that key, or during a step that sends nothing, is."""
        class Quick:
            def key(quick, *keys, hold_ms=None):
                with open(self.serial, "a") as f:
                    f.write("[APP] Settings: first frame at 956x665\n")
                return {}

            def cmd(quick, name, **args):
                return {"return": ""}
        self.assertTrue(step.run(Quick(), "key:ret", Path(self.dir.name), str(self.serial)))
        self.assertTrue(step.run(None, "until:first frame at:0", Path(self.dir.name), str(self.serial)))
        self.assertFalse(step.take(Quick(), "until:first frame at:0", Path(self.dir.name), str(self.serial)))
        Path(self.serial).write_text("[SHELL] lock screen up\n")
        step.run(Quick(), "key:ret", Path(self.dir.name), str(self.serial))
        self.assertFalse(step.take(Quick(), "until:lock screen up:0", Path(self.dir.name), str(self.serial)))


if __name__ == "__main__":
    unittest.main()
