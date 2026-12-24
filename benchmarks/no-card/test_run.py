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
"""The NO-CARD verdict and the machine it asks for, on the host.

    python3 -m unittest benchmarks/no-card/test_run.py"""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import run  # noqa: E402

SAID = "[NET-CORE] no network card started: no wired or Wi-Fi driver has run for 60 s\n"


class Verdict(unittest.TestCase):
    def test_a_boot_that_says_no_card_and_takes_no_lease_passes(self):
        self.assertEqual(run.verdict(True, "[KERNEL] up\n" + SAID), "NO-CARD: PASS")

    def test_a_boot_that_never_says_so_fails(self):
        self.assertIn("never said", run.verdict(True, "[KERNEL] up\n"))

    def test_a_lease_with_no_network_device_fails(self):
        self.assertIn("a lease", run.verdict(True, SAID + "[NET-CORE] lease 10.0.2.15/24 gw 10.0.2.2\n"))

    def test_a_step_that_did_not_happen_fails(self):
        self.assertIn("did not happen", run.verdict(False, SAID))

    def test_a_crash_fails_whatever_else_the_log_holds(self):
        self.assertIn("a crash", run.verdict(True, SAID + "[PANIC PF] at 0x0\n"))


class Machine(unittest.TestCase):
    def test_the_drive_boots_with_no_network_device_and_walks_the_steps(self):
        a = run.argv("img", "out")
        self.assertTrue(a[0].endswith(os.path.join("tools", "nonos-drive")))
        self.assertEqual(a[a.index("--qemu-arg=--net") + 1], "--qemu-arg=off")
        self.assertTrue(os.path.isfile(a[a.index("--steps") + 1]))


if __name__ == "__main__":
    unittest.main()
