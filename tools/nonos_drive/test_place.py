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

"""`place:` moves the pointer steps of a row by where its window opened,
read from the line that says so, and the shift ends with the row: a row of
a batch writes into a folder of its own. A window whose line never came is
a step that did not happen, never a shift of nothing."""

import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "userland/capsule_install/e2e"))

from nonos_drive import step  # noqa: E402
from nonos_drive.batch import RowsError, check_step  # noqa: E402

OPENED = "[WIN-OPEN] Calculator opened"


class Place(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.serial = str(Path(self.tmp.name) / "serial.log")
        self.row = Path(self.tmp.name) / "row-a"
        self.other = Path(self.tmp.name) / "row-b"
        step.PLACE.clear()

    def log(self, text):
        with open(self.serial, "a") as f:
            f.write(text)

    def pointer(self, s, out):
        with mock.patch.object(step, "glide") as glide:
            step.take(None, s, out, self.serial)
        return glide.call_args.args[1]

    def test_the_steps_move_by_where_the_window_opened(self):
        self.log(f"{OPENED}: pid 60 window 9 at 400,300\n{OPENED}: pid 69 window 7 at 471,253\n")
        self.assertTrue(step.take(None, f"place:{OPENED}:474,204", self.row, self.serial))
        self.assertEqual(self.pointer("abs:874,238", self.row), "871,287")
        self.assertEqual(self.pointer("glide:1288,339:400", self.row), "1285,388:400")
        self.assertEqual(self.pointer("abs:10,20,100,200", self.row), "7,69,100,200")

    def test_the_shift_ends_with_the_row_and_on_a_bare_place(self):
        self.log(f"{OPENED}: pid 69 window 7 at 484,214\n")
        step.take(None, f"place:{OPENED}:474,204", self.row, self.serial)
        self.assertEqual(self.pointer("abs:874,238", self.other), "874,238", "another row")
        self.assertTrue(step.take(None, "place:", self.row, self.serial))
        self.assertEqual(self.pointer("abs:1847,80", self.row), "1847,80", "screen places again")

    def test_no_line_with_a_place_is_a_step_that_did_not_happen(self):
        self.assertFalse(step.take(None, f"place:{OPENED}:474,204", self.row, self.serial))
        self.log(f"{OPENED}: pid 69\n")
        self.assertFalse(step.take(None, f"place:{OPENED}:474,204", self.row, self.serial))
        self.assertEqual(self.pointer("abs:874,238", self.row), "874,238", "nothing shifted")

    def test_the_place_is_read_after_the_text_not_before_it(self):
        self.log(f"[X] at 1,1 {OPENED}: pid 69 window 7 at 474,204\n")
        step.take(None, f"place:{OPENED}:474,204", self.row, self.serial)
        self.assertEqual(self.pointer("abs:874,238", self.row), "874,238")

    def test_the_batch_takes_place_steps_and_refuses_others(self):
        for good in ("place:", f"place:{OPENED}:474,204", "place:a:b:-3,4"):
            check_step(good)
        for bad in ("place:474,204", f"place:{OPENED}:474", f"place:{OPENED}:x,y"):
            with self.assertRaises(RowsError, msg=bad):
                check_step(bad)

    def test_the_drag_row_moves_its_window_steps_and_not_the_full_screen_ones(self):
        steps = (ROOT / "userland/desktop_proofs/boot/drag-full.steps").read_text().splitlines()
        steps = [s for s in steps if s and not s.startswith("#")]
        start = steps.index(f"place:{OPENED}:7,65")
        end = steps.index("place:")
        self.assertLess(steps.index(f"until:{OPENED}:60"), start, "placed once it opened")
        self.assertIn("abs:407,100", steps[start:end], "the title bar is moved")
        # Pressed where the drag left it: 200 right of +870,+35, along the
        # title bar, since a window as tall as the half barely moves down.
        self.assertIn("abs:1077,100", steps[start:end], "the maximize control is moved")
        self.assertIn("abs:607,100", steps[start:end], "the drag stays on the title bar's line")
        self.assertIn("abs:1847,80", steps[end:], "the full screen title bar is not")


if __name__ == "__main__":
    unittest.main()
