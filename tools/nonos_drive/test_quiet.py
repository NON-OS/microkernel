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
"""A wait for a line over a serial that says nothing names, once a quiet
spell is long enough, the line it still waits for; a wait over a log that
keeps talking, and a step that waits for no line, prints nothing more."""

import io
import sys
import tempfile
import time
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "userland/capsule_install/e2e"))

from nonos_drive import step  # noqa: E402

DEFAULT = step.QUIET_S


class Hand:
    """step.CLOCK at the time a test sets: nothing waits on it."""

    def __init__(self):
        self.now = 0.0

    def time(self):
        return self.now


class Fixture(unittest.TestCase):
    def setUp(self):
        old = (step.KEEP_AWAKE_S, step.QUIET_S, step.CLOCK)
        self.addCleanup(lambda: setattr(step, "KEEP_AWAKE_S", old[0]))
        self.addCleanup(lambda: setattr(step, "QUIET_S", old[1]))
        self.addCleanup(lambda: setattr(step, "CLOCK", old[2]))
        self.dir = Path(tempfile.mkdtemp()) / "a"
        self.dir.mkdir()
        self.serial = str(self.dir / "serial.log")
        Path(self.serial).write_text("")

    def talk(self):
        with open(self.serial, "a") as f:
            f.write("a line\n")


class Look(Fixture):
    """What the watcher says, at the times a test gives it."""

    def setUp(self):
        super().setUp()
        step.CLOCK = Hand()
        self.q = step.Quiet(self.serial, "[SIMPLEX] contact joined", every=60)

    def test_a_minute_of_silence_names_the_line_waited_for(self):
        step.CLOCK.now = 59
        self.assertIsNone(self.q.look(59))
        said = self.q.look(60)
        self.assertEqual(said, "  still waiting for '[SIMPLEX] contact joined': nothing on a/serial.log "
                               "for 60 s, 60 s into the step")

    def test_a_line_on_the_serial_starts_the_silence_again(self):
        self.talk()
        self.assertIsNone(self.q.look(90))
        self.assertIsNone(self.q.look(149))
        self.assertIn("for 60 s, 150 s into the step", self.q.look(150))

    def test_a_log_that_keeps_talking_is_never_called_quiet(self):
        for t in range(0, 600, 30):
            self.talk()
            self.assertIsNone(self.q.look(t))


class Run(Fixture):
    """The watcher beside a waiting step, on the wall clock: a spell of a
    twentieth of a second against waits ten times as long."""

    def setUp(self):
        super().setUp()
        step.CLOCK, step.KEEP_AWAKE_S, step.QUIET_S = step.Wall(), 1000, 0.05

    def said(self, s, waits=None):
        out = io.StringIO()
        with redirect_stdout(out), mock.patch.object(step, "dump"), \
                mock.patch.object(step, "until", waits or step.until):
            step.run(Keys(), s, self.dir, self.serial)
        return [line for line in out.getvalue().splitlines() if "still waiting" in line]

    def test_every_wait_for_a_line_names_it(self):
        waits = lambda _serial, _text, secs: time.sleep(secs) or False
        for s in ("then:[SIMPLEX] contact joined:1", "until:never seen:1", "logged:never seen:1",
                  "after:never seen:1"):
            with self.subTest(s):
                lines = self.said(s, waits)
                self.assertTrue(lines)
                self.assertIn(f"'{step.awaited(s)}'", lines[0])
                self.assertNotIn(":1'", lines[0])

    def test_a_step_that_waits_for_no_line_names_none(self):
        self.assertEqual(self.said("wait:0.5"), [])
        self.assertIsNone(step.awaited("wait:5"))
        self.assertIsNone(step.awaited("none:[X] y:5"))
        self.assertEqual(step.awaited("then:[SETUP] screen 2 of 14: time zone:300"),
                         "[SETUP] screen 2 of 14: time zone")
        self.assertEqual(step.awaited("then:[TERM-OPEN] SimpleX opened"), "[TERM-OPEN] SimpleX opened")

    def test_the_default_spell_is_a_minute(self):
        self.assertEqual(DEFAULT, 60)


class Keys:
    def key(self, *keys, hold_ms=None):
        return {}

    def cmd(self, *_, **__):
        return {}


if __name__ == "__main__":
    unittest.main()
