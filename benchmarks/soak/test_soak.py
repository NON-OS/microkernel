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
"""The soak verdict without a machine: a fake clock, QMP and serial log, so
a pass, a crash line, a half-written crash line, a step that does not
happen and a stopped guest each give the line they should.

    python3 -m unittest benchmarks/soak/test_soak.py"""

import os
import random
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import judge  # noqa: E402
from judge import crashes  # noqa: E402
from loop import soak  # noqa: E402


class Clock:
    """Each read moves time on by `tick` seconds."""

    def __init__(self, tick=600):
        self.t, self.tick = 0.0, tick

    def __call__(self):
        self.t += self.tick
        return self.t


class Qmp:
    def __init__(self, status="running"):
        self.status = status

    def cmd(self, name, **_):
        return {"return": {"status": self.status}}


class Serial:
    """The log grows by the next piece each time it is read."""

    def __init__(self, *pieces):
        self.pieces, self.text = list(pieces), ""

    def __call__(self):
        if self.pieces:
            self.text += self.pieces.pop(0)
        return self.text


def run(q=None, serial=None, step=lambda q, s: True, hours=1.0, steps=("wait:1",), extra=()):
    return soak(q or Qmp(), list(steps), step, serial or Serial(), hours, extra,
                log=lambda m: None, clock=Clock())


class Soak(unittest.TestCase):
    def test_quiet_run_passes_after_its_hours(self):
        self.assertRegex(run(), r"^SOAK: PASS hours=1\.\d+ cycles=\d+$")

    def test_kernel_panic_fails(self):
        r = run(serial=Serial("[INIT] up\n", "[PANIC PF] kernel stack overflow: pid=7\n"))
        self.assertIn("FAIL crash: [PANIC PF] kernel stack overflow", r)

    def test_crash_line_split_across_reads_is_seen(self):
        r = run(serial=Serial("[INIT] up\n[FA", "TAL] context lost\n"), hours=5)
        self.assertIn("FAIL crash: [FATAL] context lost", r)

    def test_image_text_given_counts_as_crash(self):
        r = run(serial=Serial("shell: died\n"), extra=("shell: died",))
        self.assertIn("FAIL crash: shell: died", r)

    def test_step_that_does_not_happen_fails(self):
        r = run(step=lambda q, s: False, steps=("until:ready:30",))
        self.assertIn("FAIL cycle 1 stopped at step 'until:ready:30'", r)

    def test_stopped_guest_fails(self):
        self.assertIn("FAIL QEMU status 'paused'", run(q=Qmp("paused")))

    def test_empty_load_is_refused(self):
        self.assertIn("FAIL the load has no steps", run(steps=()))

    def test_markers_match_only_crashes(self):
        self.assertEqual(crashes("[INIT] ok\n[PANIC] x\n[BENCH] 1 y\n"), ["[PANIC] x"])

    def test_crashes_are_exactly_the_marked_lines(self):
        rng = random.Random(0)
        pieces = ["[PANIC", " PF]", "[FATAL]", "[TRAP] fault while reporting a fault", "ok", "\n", " ", "died"]
        for _ in range(2000):
            text = "".join(rng.choice(pieces) for _ in range(rng.randrange(20)))
            marked = [l for l in text.splitlines() if any(m in l for m in judge.CRASH + ("died",))]
            self.assertEqual(crashes(text, extra=("died",)), marked)
        self.assertEqual(judge.line(False, 1.5, 3, "a step"), "SOAK: FAIL a step; hours=1.50 cycles=3")


if __name__ == "__main__":
    unittest.main()
