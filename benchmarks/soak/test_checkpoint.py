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
"""The soak in pieces without QEMU: how long each piece runs and which one
ends the soak, a soak that failed or finished refused, and the pause,
save and resume of the guest against a fake QMP that answers as QEMU does.

    python3 -m unittest benchmarks/soak/test_checkpoint.py"""

import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import checkpoint  # noqa: E402


class FakeQmp:
    """Answers each command from `replies`, {name: [reply, ...]}, the last
    reply of a list repeating; keeps every command sent."""

    def __init__(self, replies):
        self.replies, self.sent = replies, []

    def cmd(self, name, **args):
        self.sent.append((name, args))
        got = self.replies.get(name, [{"return": {}}])
        return got.pop(0) if len(got) > 1 else got[0]


class Checkpoint(unittest.TestCase):
    def test_twelve_pieces_make_a_day(self):
        done, plans = None, []
        for _ in range(12):
            hours, last = checkpoint.plan(done, 24, 2)
            plans.append(last)
            done = {"hours": (done or {"hours": 0})["hours"] + hours}
        self.assertEqual(plans, [False] * 11 + [True])
        with self.assertRaisesRegex(SystemExit, "already run"):
            checkpoint.plan(done, 24, 2)

    def test_a_failed_soak_is_never_begun_again(self):
        with self.assertRaisesRegex(SystemExit, "earlier piece failed"):
            checkpoint.plan({"hours": 4, "failed": "SOAK: FAIL crash; hours=4.00 cycles=9"}, 24, 2)

    def test_what_ran_is_saved_and_read_back(self):
        with tempfile.TemporaryDirectory() as d:
            self.assertIsNone(checkpoint.load(d))
            checkpoint.save(d, {"hours": 2.0, "cycles": 40, "pieces": 1, "image": "ab"})
            self.assertEqual(checkpoint.load(d)["cycles"], 40)
            self.assertEqual(checkpoint.incoming(d), ["-incoming", f"exec:cat {os.path.join(d, 'vm.state')}"])

    def test_the_guest_is_paused_saved_and_resumed(self):
        q = FakeQmp({"query-migrate": [{"return": {"status": "active"}}, {"return": {"status": "completed"}}]})
        checkpoint.suspend(q, "/out", sleep=lambda s: None)
        self.assertEqual([n for n, _ in q.sent], ["stop", "migrate", "query-migrate", "query-migrate"])
        self.assertEqual(q.sent[1][1], {"uri": "exec:cat > /out/vm.state"})
        q = FakeQmp({"query-status": [{"return": {"status": "inmigrate"}}, {"return": {"status": "paused"}}],
                     "query-migrate": [{"return": {"status": "completed"}}]})
        checkpoint.resume(q, sleep=lambda s: None)
        self.assertEqual(q.sent[-1], ("cont", {}))

    def test_a_guest_qemu_cannot_save_stops_the_soak(self):
        q = FakeQmp({"migrate": [{"error": {"desc": "device vvfat is not migratable"}}]})
        with self.assertRaisesRegex(SystemExit, "vvfat is not migratable"):
            checkpoint.suspend(q, "/out", clock=iter(range(10**6)).__next__, sleep=lambda s: None)
        q = FakeQmp({"query-migrate": [{"return": {"status": "failed", "error-desc": "disk full"}}]})
        with self.assertRaisesRegex(SystemExit, "disk full"):
            checkpoint.suspend(q, "/out", sleep=lambda s: None)


if __name__ == "__main__":
    unittest.main()
