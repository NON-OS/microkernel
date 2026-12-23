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
"""The soak rules no other test pins: the fault-while-reporting marker is
a crash, an `until:` step of the load is always waited for fresh with its
seconds after the last colon, and a piece resumes only once the state of
the last one is in.

    python3 -m unittest benchmarks/soak/test_judge.py"""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import checkpoint  # noqa: E402
import fresh  # noqa: E402
from judge import crashes  # noqa: E402
from test_checkpoint import FakeQmp  # noqa: E402


class Rules(unittest.TestCase):
    def test_a_fault_while_reporting_is_a_crash(self):
        line = "[TRAP] fault while reporting a fault: rip=0x1"
        self.assertEqual(crashes(f"[INIT] up\n{line}\n"), [line])

    def test_an_until_step_is_fresh_and_its_seconds_come_last(self):
        reads = []

        def serial():
            reads.append(1)
            return "x:y\n" * len(reads)

        def base(q, s):
            raise AssertionError(f"{s} went to nonos-drive")

        self.assertTrue(fresh.step(base, serial)(None, "until:x:y:5"))

    def test_a_piece_resumes_only_once_the_state_is_in(self):
        q = FakeQmp({"query-status": [{"return": {"status": "paused"}}],
                     "query-migrate": [{"return": {"status": "active"}}, {"return": {"status": "completed"}}]})
        checkpoint.resume(q, sleep=lambda s: None)
        self.assertEqual([n for n, _ in q.sent],
                         ["query-status", "query-migrate", "query-status", "query-migrate", "cont"])


if __name__ == "__main__":
    unittest.main()
