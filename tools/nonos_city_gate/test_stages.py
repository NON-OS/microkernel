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
"""Where a City boot stopped, read from its serial log."""

import unittest

from nonos_city_gate.stages import faults, reached, stopped, trail

BOOTED = "[NONOS] boot\n[SPLASH] stepped aside at 8989 ms: the desktop is up\n"
REFUSED = BOOTED + "[SPAWN] crypto: its endpoint asks caps 0x41; the capsule holds 0x1, missing 0x40\n"
PAINTED = BOOTED + "[CITY-FT] 16 agents, recorded log: frames=60 total_ms=2860 paint_fps=20 at 1918x976\n"


class Stages(unittest.TestCase):
    def test_stages_are_reached_in_order_only(self):
        self.assertEqual(reached(""), [])
        self.assertEqual(reached(BOOTED), ["kernel", "desktop"])
        self.assertEqual(reached(PAINTED), ["kernel", "desktop", "city frame"])
        # A frame line without the desktop does not skip the desktop.
        self.assertEqual(reached("[NONOS] boot\n[CITY-FT] x\n"), ["kernel"])

    def test_the_trail_names_the_stage_it_stopped_at_and_why(self):
        self.assertEqual(trail(REFUSED), [
            "[CITY-PATH] kernel: reached",
            "[CITY-PATH] desktop: reached",
            "[CITY-PATH] city frame: not reached",
            "[CITY-PATH] fault: [SPAWN] crypto: its endpoint asks caps 0x41; the capsule holds 0x1, missing 0x40",
        ])
        self.assertEqual(len(trail(PAINTED)), 3)

    def test_faults_are_failures_not_ordinary_spawn_lines(self):
        log = "[SPAWN] login spawned\n[APP-FAIL] City: no window: surface\n[PANIC] at x.rs:1\n"
        self.assertEqual(faults(log), ["[APP-FAIL] City: no window: surface", "[PANIC] at x.rs:1"])

    def test_the_terminal_failing_to_open_the_city_is_a_fault(self):
        unlisted = "[TERM-OPEN] the list failed: the desktop shell did not answer"
        unnamed = "[TERM-OPEN] no app by that name among 17 listed"
        refused = "[TERM-OPEN] City not opened: the City is off"
        log = BOOTED + "[TERM-OPEN] City opened: City opened\n"
        self.assertEqual(faults(log), [])
        for line in (unlisted, unnamed, refused):
            self.assertEqual(faults(BOOTED + line + "\n"), [line])
            self.assertIn(line, str(stopped(BOOTED + line + "\n", 1200)))

    def test_a_stop_names_the_stage_and_the_last_fault(self):
        e = stopped(REFUSED, 1200)
        self.assertIn("before city frame after 1200 s", str(e))
        self.assertIn("missing 0x40", str(e))
        self.assertIn("no fault line", str(stopped("", 10)))

    def test_past_every_stage_the_stop_names_the_step_that_timed_out(self):
        e = str(stopped(PAINTED, 180, "the look after D, on the way to the Model city look"))
        self.assertIn("the look after D, on the way to the Model city look did not come within 180 s", e)
        self.assertNotIn("stopped before", e)
        self.assertIn("the next step did not come", str(stopped(PAINTED, 5)))


if __name__ == "__main__":
    unittest.main()
