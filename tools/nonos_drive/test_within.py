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

"""`within:FIRST|SECOND:SECS` times SECOND from FIRST and passes only within
SECS: a clock the test moves prints each line at its time, so a slow open
fails as slow, a first line already there is counted from the step before,
and a line from before the step never starts the count."""

import os
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "userland/capsule_install/e2e"))

from nonos_drive import step  # noqa: E402
from nonos_drive.batch import RowsError, check_step  # noqa: E402
from nonos_drive.test_steps_files import problem  # noqa: E402

ASKED = "[APP] Calculator: asked to open"
OPEN = "[APP] Calculator: window open at"


class Clock:
    """Time that moves only when the step sleeps, printing each (at, line)
    of `lines` to the log once its time has come."""

    def __init__(self, serial, lines, t=100.0):
        self.serial, self.lines, self.t = serial, sorted(lines), t

    def time(self):
        return self.t

    def sleep(self, secs):
        self.t += secs
        while self.lines and self.lines[0][0] <= self.t:
            with open(self.serial, "a") as f:
                f.write(self.lines.pop(0)[1] + "\n")


class Within(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.serial = os.path.join(d.name, "serial.log")
        Path(self.serial).write_text("")
        self.old, self.dump = step.CLOCK, step.dump
        self.addCleanup(setattr, step, "CLOCK", self.old)
        self.addCleanup(setattr, step, "dump", self.dump)
        step.dump = lambda q, out: None

    def gap(self, lines, since=99.0, before=""):
        Path(self.serial).write_text(before)
        step.CLOCK = Clock(self.serial, lines)
        return step.within(self.serial, len(before), since, ASKED, OPEN, secs=30)

    def test_the_gap_is_from_the_first_line_to_the_second(self):
        got = self.gap([(101.0, ASKED), (102.5, OPEN + " 800x600")])
        self.assertAlmostEqual(got, 1.5, delta=2 * step.WITHIN_POLL)

    def test_a_first_line_already_there_counts_from_the_step_before(self):
        Path(self.serial).write_text("")
        step.CLOCK = Clock(self.serial, [(100.4, OPEN + " 800x600")])
        with open(self.serial, "a") as f:
            f.write(ASKED + "\n")
        got = step.within(self.serial, 0, 98.0, ASKED, OPEN, secs=30)
        self.assertGreaterEqual(got, 100.4 - 98.0)

    def test_a_second_line_before_the_first_does_not_close_the_gap(self):
        got = self.gap([(100.5, OPEN + " 1x1"), (101.0, ASKED), (104.0, OPEN + " 800x600")])
        self.assertAlmostEqual(got, 3.0, delta=2 * step.WITHIN_POLL)

    def test_lines_from_before_the_step_are_not_read(self):
        got = self.gap([(101.0, ASKED), (101.5, OPEN)], before=ASKED + "\n" + OPEN + "\n")
        self.assertAlmostEqual(got, 0.5, delta=2 * step.WITHIN_POLL)

    def test_a_missing_line_is_none_or_never(self):
        self.assertIsNone(self.gap([]))
        self.assertEqual(self.gap([(101.0, ASKED)]), float("inf"))

    def test_the_step_passes_within_the_bound_and_fails_past_it(self):
        def run(lines):
            Path(self.serial).write_text("")
            step.CLOCK = Clock(self.serial, lines)
            step.BEGAN.pop(self.serial, None)
            step.BEGAN_AT.pop(self.serial, None)
            return step.take(None, f"within:{ASKED}|{OPEN}:2", None, self.serial)
        self.assertTrue(run([(101.0, ASKED), (102.9, OPEN + " 1x1")]))
        self.assertFalse(run([(101.0, ASKED), (103.2, OPEN + " 1x1")]))
        self.assertFalse(run([(101.0, ASKED)]))

    def test_a_first_line_the_key_step_brought_about_is_met(self):
        # The key step began at 99 with an empty log; the app asked to open
        # while it still ran, and the window came at 100.8.
        Path(self.serial).write_text("")
        step.BEGAN[self.serial], step.BEGAN_AT[self.serial] = 0, 99.0
        with open(self.serial, "a") as f:
            f.write(ASKED + "\n")
        step.CLOCK = Clock(self.serial, [(100.8, OPEN + " 1x1")])
        self.assertTrue(step.take(None, f"within:{ASKED}|{OPEN}:2", None, self.serial))
        step.BEGAN[self.serial], step.BEGAN_AT[self.serial] = 0, 97.0
        Path(self.serial).write_text(ASKED + "\n")
        step.CLOCK = Clock(self.serial, [(100.8, OPEN + " 1x1")])
        self.assertFalse(step.take(None, f"within:{ASKED}|{OPEN}:2", None, self.serial),
                         "counted from when the key step began, 3.8 s")

    def test_the_step_is_read_by_both_checkers(self):
        for good in (f"within:{ASKED}|{OPEN}:2", f"within:a|b:1.5"):
            self.assertIsNone(problem(good))
            check_step(good)
        for bad in ("within:a:2", "within:a|b|c:2", "within:a|:2", "within:a|b:x"):
            self.assertIsNotNone(problem(bad), bad)
            with self.assertRaises(RowsError, msg=bad):
                check_step(bad)


if __name__ == "__main__":
    unittest.main()
