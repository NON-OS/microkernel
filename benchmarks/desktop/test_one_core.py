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
"""The verdict of the one-core desktop run, held on serial logs written here.
The trace rows are those of the compositor's host harness
(compositor_proofs examples/frame_trace.rs), which prints the capsule's
format."""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from one_core import judge, rows  # noqa: E402

HEAD = "[FTRACE] # clock=tsc ticks_per_ms=2000000\n[FTRACE] frame,ready_ns,wake_ns,damage_ns,composite_ns,flip_ns,total_ns,rects,pixels\n"
OPEN = "[WIN-OPEN] Calculator opened: pid 41 window 3 at 474,204\n"
CLOSE = "[WIN-CLOSE] Calculator closed: pid 41 window 3\n"


def trace(n, composite=4_000_000, flip=9_000_000, ready=""):
    return "".join(f"[FTRACE] {i},{ready},,800,{composite + i},{flip},{composite + flip + 800 + i},1,532951\r\n"
                   for i in range(n))


class Verdict(unittest.TestCase):
    def test_a_run_says_the_frame_and_its_slowest_stage(self):
        line = judge(OPEN + HEAD + trace(60) + CLOSE)
        self.assertTrue(line.startswith("DESKTOP-ONE-CORE: PASS frames=60 frame_ms=13.00/13.00 slowest=flip"), line)
        self.assertIn("composite_ms=4.00/4.00", line)
        self.assertIn("flip_ms=9.00/9.00", line)
        self.assertNotIn("ready_ms", line, "a stage no frame had is left out")

    def test_the_host_harness_rows_read(self):
        real = "[FTRACE] 0,,,777,782978,364682,1148437,1,518400\n[FTRACE] 1,,,433,523910,268036,792379,1,526592\n"
        got = rows(real)
        self.assertEqual(got[0], {"damage": 777, "composite": 782978, "flip": 364682, "total": 1148437, "pixels": 518400})
        self.assertEqual(len(got), 2)

    def test_the_slowest_stage_is_by_the_time_it_took_in_all(self):
        line = judge(OPEN + HEAD + trace(40, composite=20_000_000, flip=1_000_000, ready="500") + CLOSE)
        self.assertIn("slowest=composite", line)
        self.assertIn("ready_ms=0.00/0.00", line)

    def test_too_few_frames_fail(self):
        line = judge(OPEN + HEAD + trace(5) + CLOSE)
        self.assertEqual(line, "DESKTOP-ONE-CORE: FAIL 5 [FTRACE] frames, fewer than 30")

    def test_a_window_that_never_opened_fails(self):
        self.assertTrue(judge(HEAD + trace(60) + CLOSE).startswith("DESKTOP-ONE-CORE: FAIL "))

    def test_a_panic_fails(self):
        self.assertTrue(judge(OPEN + HEAD + trace(60) + "panicked at x\n" + CLOSE).startswith("DESKTOP-ONE-CORE: FAIL "))


class Steps(unittest.TestCase):
    def test_every_step_parses(self):
        tools = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "tools", "nonos_drive")
        sys.path.insert(0, os.path.normpath(tools))
        from test_steps_files import problem, steps  # noqa: E402
        from pathlib import Path
        here = Path(__file__).resolve().parent / "drag-trace.steps"
        for s in steps(here):
            self.assertIsNone(problem(s), s)
        self.assertIn("key:ctrl+alt+shift+f", steps(here), "the trace is turned on")


if __name__ == "__main__":
    unittest.main()
