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
"""`rounds:DONE:MOST:STEP;STEP` takes its round again until DONE is printed,
at most MOST times: a suite that stops in batches is resumed to its end by
the row itself, however many batches it takes, and the steps files of the
test image and the batch both read the step."""

import math
import re
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "userland/capsule_install/e2e"))

from nonos_drive import batch, step  # noqa: E402
from nonos_drive.test_steps_files import problem  # noqa: E402

ROUND = "rounds:SUMMARY total:{most}:key:ctrl+c;type:suite resume;key:ret;upto:BATCH|SUMMARY:300"


class Suite:
    """A machine whose suite runs one batch per `suite resume` typed and
    prints its summary after `batches` of them."""

    def __init__(self, serial, batches):
        self.serial, self.left, self.typed, self.line = serial, batches, 0, ""

    def key(self, *keys, hold_ms=None):
        if keys == ("ret",) and self.line == "suite resume":
            self.run()
        self.line = ""
        return {}

    def cmd(self, *_, **__):
        """A failed step dumps the machine; this one has no registers."""
        return {}

    def type_text(self, text):
        self.line += text

    def run(self):
        self.typed += 1
        self.left -= 1
        line = "SUMMARY total 9 pass 9" if self.left == 0 else f"BATCH stops before {self.typed}"
        with open(self.serial, "a") as f:
            f.write(line + "\n")


class Rounds(unittest.TestCase):
    def setUp(self):
        self.dir = Path(tempfile.mkdtemp())
        self.serial = str(self.dir / "serial.log")
        Path(self.serial).write_text("SUMMARY total of a run before\n")
        self.sleep = step.time.sleep
        step.time.sleep = lambda s: None

    def tearDown(self):
        step.time.sleep = self.sleep

    def test_the_row_resumes_until_the_summary_and_no_further(self):
        q = Suite(self.serial, 23)
        self.assertTrue(step.run(q, ROUND.format(most=40), self.dir, self.serial))
        self.assertEqual(q.typed, 23, "every batch resumed, none after the summary")
        self.assertTrue(step.run(q, "ends:SUMMARY total|BATCH:0", self.dir, self.serial))

    def test_the_most_rounds_bound_the_row_and_the_verdict_then_fails(self):
        q = Suite(self.serial, 23)
        self.assertTrue(step.run(q, ROUND.format(most=5), self.dir, self.serial))
        self.assertEqual(q.typed, 5)
        self.assertFalse(step.run(q, "ends:SUMMARY total|BATCH:0", self.dir, self.serial))

    def test_a_round_whose_step_did_not_happen_ends_the_row(self):
        q = Suite(self.serial, 23)
        bad = "rounds:SUMMARY total:40:type:suite resume;key:ret;then:never printed:0"
        self.assertFalse(step.run(q, bad, self.dir, self.serial))
        self.assertEqual(q.typed, 1)

    def test_the_steps_files_and_the_batch_read_it(self):
        good = ROUND.format(most=40)
        self.assertIsNone(problem(good))
        batch.check_step(good)
        for bad in ("rounds:SUMMARY:0:wait:1", "rounds:SUMMARY:3:", "rounds:S:3:expect:x:1",
                    "rounds:S:3:rounds:S:3:wait:1", "rounds:S:3:wait:soon"):
            with self.assertRaises(batch.RowsError, msg=bad):
                batch.check_step(bad)

    def test_the_long_rows_resume_by_themselves_within_three_measured_runs(self):
        """Each row resumes its suite to the SUMMARY, and its most rounds are
        three times the measured run its comment names, at the most time a
        round of it takes: the wait for the unlock, the Ctrl-C and its upto."""
        for rel, name in (("userland/nonos_ruby/test/ruby-test.steps", "ruby-test"),
                          ("userland/nonos_erlang/test/erlang-test.steps", "erlang-test"),
                          ("userland/nonos_java/test/java-test.steps", "java-test"),
                          ("userland/nonos_musl/test/libc-test.steps", "libc-test")):
            text = (ROOT / rel).read_text()
            with self.subTest(rel):
                ss = [l for l in text.splitlines() if l.startswith("rounds:")]
                self.assertEqual(len(ss), 1)
                done, most, body = ss[0][len("rounds:"):].split(":", 2)
                self.assertEqual(done, "SUMMARY total")
                self.assertIn(f";type:{name} resume;", body)
                said = re.search(r"measured run of (\d+) s,? at (\d+) s a round", text.replace("\n# ", " "))
                self.assertIsNotNone(said, "the comment names the measured run")
                run, per = int(said.group(1)), int(said.group(2))
                waits = sum(float(s.rsplit(":", 1)[1]) for s in body.split(";") if s.startswith(("wait:", "upto:")))
                self.assertEqual(per, waits, "a round takes its waits and its upto")
                self.assertEqual(int(most), math.ceil(3 * run / per))


if __name__ == "__main__":
    unittest.main()
