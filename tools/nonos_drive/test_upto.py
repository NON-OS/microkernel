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
"""`upto:A|B:SECS` ends on the first of its lines said since the step before
began, or after SECS, and never fails the run: a round of a test runner
that says BATCH or SUMMARY when it stops goes on at once, and one that hung
and said nothing waits the time the fixed wait it stands for did."""

import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "userland/capsule_install/e2e"))

from nonos_drive import step  # noqa: E402
from nonos_drive.test_steps_files import problem  # noqa: E402


class Upto(unittest.TestCase):
    def setUp(self):
        self.serial = str(Path(tempfile.mkdtemp()) / "serial.log")
        Path(self.serial).write_text("RUN 1 old\nSUMMARY of a run before\n")
        self.start = step.size(self.serial)
        self.sleep = step.time.sleep
        step.time.sleep = lambda s: None

    def tearDown(self):
        step.time.sleep = self.sleep

    def say(self, line):
        with open(self.serial, "a") as f:
            f.write(line + "\n")

    def test_the_first_line_said_since_the_step_before_ends_it(self):
        self.say("RUN 7 strings")
        self.say("BATCH stops before 8 tpack: run lua-test resume")
        hit = step.upto(self.serial, self.start, ["BATCH", "SUMMARY"], 300)
        self.assertEqual(hit, "BATCH")

    def test_a_line_said_before_the_step_before_is_not_met(self):
        hit = step.upto(self.serial, self.start, ["SUMMARY"], 0)
        self.assertIsNone(hit, "the summary of the run before is not this round")

    def test_a_round_that_says_nothing_waits_out_its_time(self):
        self.assertIsNone(step.upto(self.serial, self.start, ["BATCH"], 0))

    def test_the_steps_files_spell_it_whole(self):
        self.assertIsNone(problem("upto:BATCH|SUMMARY:300"))
        self.assertIsNotNone(problem("upto:BATCH|:300"), "an empty line to wait for")
        self.assertIsNotNone(problem("upto:BATCH"), "no seconds")


if __name__ == "__main__":
    unittest.main()
