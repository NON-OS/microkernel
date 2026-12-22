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
"""The boot gap reader against a kernel log in the form a guest prints:
the longest gaps first, in milliseconds, with the messages on each side,
and no section from runs that printed no kernel log.

    python3 -m unittest benchmarks/kernel-latency/test_bootlog.py"""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import bootlog  # noqa: E402

LOG = """LINUX boot first_user_ms=315
LINUX dmesg <6>[    0.000000] Linux version 6.18.54
LINUX dmesg <6>[    0.120000] smp: Brought up 1 node, 4 CPUs
LINUX dmesg <5>[    0.700000] random: crng init done
LINUX dmesg <6>[    0.705000] Freeing initrd memory: 1796K
LINUX latency futex call and reply: p50=1 p90=2 n=2000 clock=tsc
"""


class BootLog(unittest.TestCase):
    def test_the_longest_gaps_come_first(self):
        got = bootlog.gaps(LOG)
        self.assertEqual([round(ms) for ms, _, _ in got], [580, 120, 5])
        self.assertEqual(got[0][1:], ("smp: Brought up 1 node, 4 CPUs", "random: crng init done"))

    def test_the_section_names_each_log_and_skips_runs_without_one(self):
        text = bootlog.section([("Linux, KVM guest", "/out/linux-0.log", LOG), ("Linux, host", "/out/host-0.log", "x")])
        self.assertIn("| linux-0.log | 580 | smp: Brought up 1 node, 4 CPUs | random: crng init done |", text)
        self.assertNotIn("host-0.log", text)
        self.assertEqual(bootlog.section([("Linux, host", "/h", "no log\n")]), "")


if __name__ == "__main__":
    unittest.main()
