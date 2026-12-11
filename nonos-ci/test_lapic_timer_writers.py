#!/usr/bin/env python3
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
"""lapic_timer_writers holds the timer to wake_timer."""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lapic_timer_writers import findings  # noqa: E402

OTHER = "src/drivers/x.rs"


class Writers(unittest.TestCase):
    def test_a_stray_arm_or_stop_is_caught(self):
        for code in ("    stop_timer();", "crate::sys::apic::arm_oneshot(0);", "apic::timer_mask();"):
            self.assertEqual(len(findings(OTHER, code)), 1, code)

    def test_a_stray_register_write_is_caught(self):
        self.assertEqual(len(findings(OTHER, "lapic_write_raw(LAPIC_TIMER_INIT, 0);")), 1)
        self.assertEqual(len(findings(OTHER, "wrmsr(IA32_TSC_DEADLINE, t);")), 1)

    def test_the_allowed_files_definitions_reads_and_comments_pass(self):
        wake = "src/arch/x86_64/interrupt/apic/preemption/wake_timer.rs"
        self.assertEqual(findings(wake, "    arm_oneshot(n);"), [])
        self.assertEqual(findings(OTHER, "pub fn stop_timer() {"), [])
        self.assertEqual(findings(OTHER, "let v = lapic_read_raw(LAPIC_TIMER_INIT);"), [])
        self.assertEqual(findings(OTHER, "// stop_timer() is not called here"), [])


if __name__ == "__main__":
    unittest.main()
