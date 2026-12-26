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
"""`ends:WANT|STOP:SECS` judges the last round, read from where its `upto`
began: WANT passes, STOP fails at once with its own line, as a runner that
stopped at a batch leaves no one to print the summary, and silence fails
once SECS pass with the last line of the log."""

import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "userland/capsule_install/e2e"))

from nonos_drive import step  # noqa: E402
from nonos_drive.test_steps_files import problem, steps, steps_files  # noqa: E402

WANT = ["SUMMARY total", "BATCH"]


class Ends(unittest.TestCase):
    def setUp(self):
        self.serial = str(Path(tempfile.mkdtemp()) / "serial.log")
        Path(self.serial).write_text("BATCH stops before 3 a: run java-test kotlin resume\n")
        self.start = step.size(self.serial)
        self.sleep = step.time.sleep
        step.time.sleep = lambda s: None

    def tearDown(self):
        step.time.sleep = self.sleep

    def say(self, line):
        with open(self.serial, "a") as f:
            f.write(line + "\n")

    def test_the_summary_of_the_last_round_passes(self):
        self.say("RUN 3 a")
        self.say("SUMMARY total 4 pass 4 fail 0 crash 0 timeout 0 skip 0")
        self.assertEqual(step.ends(self.serial, self.start, WANT, 900)[0], "SUMMARY total")

    def test_a_round_stopped_at_a_batch_ends_at_once_with_its_line(self):
        self.say("RUN 3 a")
        self.say("BATCH stops before 41 strings/split: run java-test kotlin resume")
        hit, line = step.ends(self.serial, self.start, WANT, 900)
        self.assertEqual(hit, "BATCH")
        self.assertEqual(line, "BATCH stops before 41 strings/split: run java-test kotlin resume")

    def test_a_batch_line_of_a_round_before_is_not_this_round(self):
        self.say("RUN 3 a")
        hit, line = step.ends(self.serial, self.start, WANT, 0)
        self.assertIsNone(hit)
        self.assertEqual(line, "RUN 3 a", "the last line says where it stood")

    def test_the_step_reads_from_the_last_upto(self):
        Path(self.serial).write_text("")
        step.BEGAN.pop(self.serial, None)
        step.ROUND.pop(self.serial, None)
        machine = type("M", (), {"shot": lambda *a: True})()
        self.assertTrue(step.run(machine, "upto:BATCH|SUMMARY:0", Path(tempfile.mkdtemp()), self.serial))
        self.say("SUMMARY total 1 pass 1 fail 0 crash 0 timeout 0 skip 0")
        self.assertTrue(step.run(machine, "wait:0", Path(tempfile.mkdtemp()), self.serial))
        self.assertTrue(step.run(machine, "ends:SUMMARY total|BATCH:0", Path(tempfile.mkdtemp()), self.serial))

    def test_the_steps_files_spell_it_whole_and_after_an_upto(self):
        self.assertIsNone(problem("ends:SUMMARY total|BATCH:900"))
        self.assertIsNotNone(problem("ends:SUMMARY total|:900"), "an empty line to wait for")
        self.assertIsNotNone(problem("ends:SUMMARY total"), "no seconds")
        for path in steps_files():
            ss = steps(path)
            for i, s in enumerate(ss):
                if s.startswith("ends:"):
                    with self.subTest(file=str(path.relative_to(ROOT))):
                        self.assertTrue(any(t.startswith("upto:") or t.startswith("rounds:") and ";upto:" in t
                                            for t in ss[:i]), path)


if __name__ == "__main__":
    unittest.main()
