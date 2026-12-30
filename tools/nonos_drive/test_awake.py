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
"""A step that waits taps a lone Shift every KEEP_AWAKE_S, so the auto-lock
of the shell (5 minutes with no input) never comes up during a long wait
and what the next step types reaches the console, not the lock screen; a
step that sends keys of its own is left as it is."""

import sys
import tempfile
import threading
import unittest
from unittest import mock
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "userland/capsule_install/e2e"))

from nonos_drive import step  # noqa: E402


class Keys:
    def __init__(self):
        self.keys, self.calls = [], 0
        self.lock, self.overlap = threading.Lock(), False

    def cmd(self, *_, **__):
        """The dump of a wait that did not happen, one call at a time too."""
        if not self.lock.acquire(blocking=False):
            self.overlap = True
            return {}
        self.calls += 1
        step.time.sleep(0.05)
        self.lock.release()
        return {}

    def key(self, *keys, hold_ms=None):
        if not self.lock.acquire(blocking=False):
            self.overlap = True
            return {}
        try:
            self.keys.append(keys)
            return {}
        finally:
            self.lock.release()


class Virtual:
    """step.CLOCK for a test: its time moves only when the step sleeps, and
    a sleep walks it to each tap that falls due and holds it there until the
    tap is taken. So the taps of a wait are counted by the time the code is
    given, the same on a slow machine as on a fast one."""

    # How long a sleep waits for the tap thread to come back to its next
    # wait: a thread that stalled, never a measure of the taps.
    STALL_S = 30

    def __init__(self):
        self.now, self.due, self.cv = 0.0, [], threading.Condition()

    def time(self):
        return self.now

    def wait(self, event, secs):
        with self.cv:
            at = self.now + secs
            self.due.append(at)
            self.cv.notify_all()
            while not (event.is_set() or self.now >= at):
                self.cv.wait(0.05)      # a set event does not notify
            self.due.remove(at)
            self.cv.notify_all()
            return event.is_set()

    def sleep(self, secs):
        with self.cv:
            end = self.now + secs
            while True:
                self.cv.wait_for(lambda: self.due and min(self.due) > self.now, self.STALL_S)
                self.now = min(min(self.due, default=end), end)
                self.cv.notify_all()
                if self.now >= end:
                    return


class Awake(unittest.TestCase):
    def setUp(self):
        self.every, step.KEEP_AWAKE_S = step.KEEP_AWAKE_S, 0.02
        self.clock, step.CLOCK = step.CLOCK, Virtual()
        self.dir = Path(tempfile.mkdtemp())
        self.serial = str(self.dir / "serial.log")
        Path(self.serial).write_text("")

    def tearDown(self):
        step.KEEP_AWAKE_S, step.CLOCK = self.every, self.clock

    def test_a_long_wait_taps_shift_and_nothing_else(self):
        q = Keys()
        self.assertTrue(step.run(q, "wait:0.3", self.dir, self.serial))
        self.assertGreaterEqual(len(q.keys), 3)
        self.assertEqual(set(q.keys), {("shift",)})

    def test_an_upto_and_a_then_keep_it_awake_too(self):
        # until keeps the wall time of the install steps; standing in, it
        # waits the same seconds on the clock the step is given.
        waits = lambda _serial, _text, secs: step.CLOCK.sleep(secs) or False
        for s in ("upto:SUMMARY:1", "then:never:1", "until:never:1"):
            q = Keys()
            with mock.patch.object(step, "until", waits):
                step.run(q, s, self.dir, self.serial)
            with self.subTest(s):
                self.assertGreaterEqual(len(q.keys), 2)

    def test_a_tap_never_meets_a_call_of_the_step(self):
        # On the clock of the wall: the dump of the missed line holds the
        # socket for longer than the taps stand apart.
        step.CLOCK = self.clock
        q = Keys()
        self.assertFalse(step.run(q, "then:never:1", self.dir, self.serial))
        self.assertGreater(q.calls, 0)
        self.assertFalse(q.overlap)

    def test_a_key_step_sends_only_its_key(self):
        # On the clock of the wall, as the step itself waits its key out.
        step.CLOCK = self.clock
        q = Keys()
        self.assertTrue(step.run(q, "key:ret", self.dir, self.serial))
        self.assertEqual(q.keys, [("ret",)])

    def test_the_taps_stop_with_the_step(self):
        step.CLOCK = self.clock
        q = Keys()
        step.run(q, "wait:0.1", self.dir, self.serial)
        after = len(q.keys)
        step.time.sleep(0.15)
        self.assertEqual(len(q.keys), after)

    def test_the_default_is_well_inside_the_auto_lock(self):
        self.assertLess(self.every, 5 * 60 / 2)


if __name__ == "__main__":
    unittest.main()
