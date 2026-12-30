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
"""`reply:QUESTION|END:WORDS` types WORDS and Enter only when the last round
ended on its question: a run that ended first is left with nothing typed
after it, and the next `upto` reads from where that run began, so it ends
on the line the run already said and not on a wait out of its time."""

import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "userland/capsule_install/e2e"))

from nonos_drive import step  # noqa: E402
from nonos_drive.batch import RowsError, check_step  # noqa: E402
from nonos_drive.test_steps_files import problem, steps, steps_files  # noqa: E402

ASK = "upto:run: type yes to have the coder write|run: not started:|agent: :0"
REPLY = "reply:run: type yes to have the coder write|run: not started:|agent: :yes"
LAST = "upto:: shipped, sha256 |not shipped: |run: not started::0"


class Machine:
    """A machine of a test: what was typed on it, key by key."""

    def __init__(self):
        self.typed = []

    def type_text(self, text):
        self.typed.append(text)

    def key(self, *keys, **_):
        self.typed.append("+".join(keys))
        return {}

    def shot(self, *_):
        return {}


class Reply(unittest.TestCase):
    def setUp(self):
        self.serial = str(Path(tempfile.mkdtemp()) / "serial.log")
        Path(self.serial).write_text("[TERM-JOB] the job in front ended with status 0 after 3 ms\n")
        for kept in (step.BEGAN, step.ROUND, step.FROM, step.LAST):
            kept.pop(self.serial, None)
        self.sleep = step.time.sleep
        step.time.sleep = lambda s: None
        self.q, self.out, self.said = Machine(), Path(tempfile.mkdtemp()), []
        step.print = lambda *a, **k: self.said.append(" ".join(str(x) for x in a))

    def tearDown(self):
        step.time.sleep = self.sleep
        del step.print

    def say(self, line):
        with open(self.serial, "a") as f:
            f.write(line + "\n")

    def take(self, s):
        return step.run(self.q, s, self.out, self.serial)

    def test_a_run_that_did_not_start_has_nothing_typed_after_it(self):
        """The end of run 52698724350 (agent-live): engine.tide had exited
        before the goal was typed, the agent said so and ended, and the
        drive then typed yes at the shell and waited out 7200 s for a line
        said before its wait began."""
        self.assertTrue(self.take("wait:0"))
        self.say("engine: coder-1.5b: engine.tide is not running on this machine")
        self.say("run: not started: engine.tide is not running, so nothing was started.")
        self.say("[EXIT] code=4 tool.agent")
        self.assertTrue(self.take(ASK))
        self.say("[TERM-JOB] the job in front ended with status 4 after 25 ms")
        self.assertTrue(self.take(REPLY))
        self.assertEqual(self.q.typed, [], "nothing goes to the shell after the agent ended")
        self.assertTrue(any("nothing typed, the round ended on: run: not started" in s for s in self.said),
                        self.said)
        self.assertTrue(self.take(LAST))
        self.assertIn("upto", self.said[-1])
        self.assertTrue(self.said[-1].endswith(": run: not started:"), self.said[-1])
        self.say("[SHELL] power: off asked")
        self.assertTrue(self.take("wait:0"))
        self.assertTrue(self.take("upto:run: not started:|[SHELL] power: off asked:0"))
        self.assertTrue(self.said[-1].endswith("none in 0 s"), "a round after reads from its own start")

    def test_a_run_that_asked_gets_its_answer(self):
        self.assertTrue(self.take("wait:0"))
        self.say("planner: plans the goal: add two numbers")
        self.say("run: type yes to have the coder write add.py against these tests; anything else stops here")
        self.assertTrue(self.take(ASK))
        self.assertTrue(self.take(REPLY))
        self.assertEqual(self.q.typed, ["yes", "ret"])
        self.say("run: add.py: shipped, sha256 00")
        self.assertTrue(self.take(LAST))
        self.assertTrue(self.said[-1].endswith(": : shipped, sha256 "), self.said[-1])

    def test_a_typed_reply_is_input_a_wait_after_it_reads_from(self):
        """What the answer brings is printed as soon as Enter lands, before
        the next step begins: a wait after a typed reply counts it, as one
        after a typed line does."""
        self.assertTrue(self.take("wait:0"))
        self.say("run: type yes to have the coder write add.py against these tests; anything else stops here")
        self.assertTrue(self.take(ASK))
        self.assertTrue(self.take(REPLY))
        self.say("tester: the sealed test of add.py fails first")
        self.assertTrue(self.take("until:fails first:0"))

    def test_a_run_refused_by_its_words_has_nothing_typed_after_it(self):
        self.assertTrue(self.take("wait:0"))
        self.say("agent: no goal was given")
        self.assertTrue(self.take(ASK))
        self.assertTrue(self.take(REPLY))
        self.assertEqual(self.q.typed, [])

    def test_a_question_never_asked_has_nothing_typed(self):
        self.assertTrue(self.take("wait:0"))
        self.say("planner: plans the goal: add two numbers")
        self.assertTrue(self.take(ASK))
        self.assertTrue(self.take(REPLY))
        self.assertEqual(self.q.typed, [], "the shell is not given an answer to a question no one asked")

    def test_the_question_of_an_earlier_round_is_not_this_round(self):
        self.say("run: type yes to have the coder write add.py against these tests; anything else stops here")
        self.assertTrue(self.take("wait:0"))
        self.say("run: not started: engine.tide is not running, so nothing was started.")
        self.assertTrue(self.take(ASK))
        self.assertTrue(self.take(REPLY))
        self.assertEqual(self.q.typed, [])

    def test_a_row_may_hold_it_and_only_whole(self):
        check_step(REPLY)
        for bad in ("reply:yes", "reply:run: type yes|:yes", "reply:run: type yes:"):
            with self.subTest(step=bad), self.assertRaises(RowsError):
                check_step(bad)

    def test_the_steps_files_spell_it_whole_and_after_an_upto(self):
        self.assertIsNone(problem(REPLY))
        self.assertIsNotNone(problem("reply:run: type yes|:yes"), "an empty line to read")
        self.assertIsNotNone(problem("reply:run: type yes:"), "nothing to type")
        self.assertIsNotNone(problem("reply:yes"), "no question")
        replies = 0
        for path in steps_files():
            ss = steps(path)
            for i, s in enumerate(ss):
                if s.startswith("reply:"):
                    replies += 1
                    with self.subTest(file=str(path.relative_to(ROOT))):
                        self.assertTrue(ss[i - 1].startswith("upto:"), path)
                        self.assertEqual(ss[i - 1].rpartition(":")[0][len("upto:"):],
                                         s.rpartition(":")[0][len("reply:"):], path)
        self.assertGreaterEqual(replies, 2, "the agent-live walk and row answer through reply")


if __name__ == "__main__":
    unittest.main()
