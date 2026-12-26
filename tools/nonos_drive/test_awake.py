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
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "userland/capsule_install/e2e"))

from nonos_drive import step  # noqa: E402


class Keys:
    def __init__(self):
        self.keys, self.lock, self.overlap = [], threading.Lock(), False

    def cmd(self, *_, **__):
        """The dump of a wait that did not happen, one call at a time too."""
        if not self.lock.acquire(blocking=False):
            self.overlap = True
            return {}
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


class Awake(unittest.TestCase):
    def setUp(self):
        self.every, step.KEEP_AWAKE_S = step.KEEP_AWAKE_S, 0.02
        self.dir = Path(tempfile.mkdtemp())
        self.serial = str(self.dir / "serial.log")
        Path(self.serial).write_text("")

    def tearDown(self):
        step.KEEP_AWAKE_S = self.every

    def test_a_long_wait_taps_shift_and_nothing_else(self):
        q = Keys()
        self.assertTrue(step.run(q, "wait:0.3", self.dir, self.serial))
        self.assertGreaterEqual(len(q.keys), 3)
        self.assertEqual(set(q.keys), {("shift",)})

    def test_an_upto_and_a_then_keep_it_awake_too(self):
        for s in ("upto:SUMMARY:1", "then:never:1", "until:never:1"):
            q = Keys()
            step.run(q, s, self.dir, self.serial)
            with self.subTest(s):
                self.assertGreaterEqual(len(q.keys), 2)
                self.assertFalse(q.overlap)

    def test_a_key_step_sends_only_its_key(self):
        q = Keys()
        self.assertTrue(step.run(q, "key:ret", self.dir, self.serial))
        self.assertEqual(q.keys, [("ret",)])

    def test_the_taps_stop_with_the_step(self):
        q = Keys()
        step.run(q, "wait:0.1", self.dir, self.serial)
        after = len(q.keys)
        step.time.sleep(0.15)
        self.assertEqual(len(q.keys), after)

    def test_the_default_is_well_inside_the_auto_lock(self):
        self.assertLess(self.every, 5 * 60 / 2)


if __name__ == "__main__":
    unittest.main()
