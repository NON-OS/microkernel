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
"""Compare libc, libc++ or CPython test verdicts against completed Linux results."""
"""libc-test in bounded boots: the steps of one boot, and where the next
one starts (rounds.py)."""

import unittest

from nonos_libc_compare import rounds

LINES = [l.strip() for l in rounds.STEPS.read_text().splitlines()]
STEPS = [l for l in LINES if l and not l.startswith("#")]


class Rounds(unittest.TestCase):
    def test_the_whole_run_is_the_committed_steps(self):
        setup, one = rounds.split(STEPS)
        count = STEPS.count(rounds.RESUME)
        self.assertEqual(rounds.steps(STEPS, 0, count), STEPS)
        self.assertEqual(one[0], "type:libctest1", "a round unlocks first")
        self.assertEqual(one[-1], "shot:run-01")

    def test_a_later_boot_starts_the_runner_at_its_test(self):
        out = rounds.steps(STEPS, 147, 3)
        setup, one = rounds.split(STEPS)
        self.assertEqual(out[:len(setup)], setup)
        self.assertEqual(len(out), len(setup) + 3 * len(one))
        commands = [l for l in out if l.startswith("type:libc-test")]
        self.assertEqual(commands, ["type:libc-test 147", rounds.RESUME, rounds.RESUME])
        self.assertEqual([l for l in out if l.startswith("shot:run-")],
                         ["shot:run-01", "shot:run-02", "shot:run-03"])

    def test_a_boot_needs_a_round_and_a_real_index(self):
        with self.assertRaises(ValueError):
            rounds.steps(STEPS, 0, 0)
        with self.assertRaises(ValueError):
            rounds.steps(STEPS, -1, 2)

    def test_the_next_boot_starts_past_the_last_test_begun(self):
        first = "[serial] RUN 0 a\nPASS a\nRUN 1 b\nPASS b\nBATCH stops before 2 c\n"
        second = "\x1b[0mRUN 2 c\nPASS c\nRUN 3 d\n"
        self.assertEqual(rounds.next_start([]), 0)
        self.assertEqual(rounds.next_start([first]), 2)
        self.assertEqual(rounds.next_start([first, second]), 4, "d began and hung: it is left")

    def test_a_summary_ends_the_run(self):
        done = "RUN 9 z\nPASS z\nSUMMARY total 10 pass 10 fail 0 crash 0 timeout 0 skip 0\n"
        self.assertIsNone(rounds.next_start(["RUN 0 a\n", done]))


if __name__ == "__main__":
    unittest.main()
