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
"""The LATE-LINK verdict and the machine it asks for, on the host.

    python3 -m unittest benchmarks/late-link/test_run.py"""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import run  # noqa: E402

DESKTOP = "[KERNEL] spawn name=desktop_shell pid 12\n"
BIND = "[NET-CORE] bind: interface up on virtio_net\n"
LEASE = "[DHCP] lease 10.0.2.15/24 gw 10.0.2.2 from 10.0.2.2\n"
GATEWAY = "[NET-NYM] gateway bound 1.2.3.4\n"


class Verdict(unittest.TestCase):
    def test_a_bind_and_lease_after_the_desktop_then_the_gateway_pass(self):
        self.assertEqual(run.verdict(True, DESKTOP + BIND + LEASE + GATEWAY), "LATE-LINK: PASS")

    def test_a_lease_before_the_link_came_up_fails(self):
        self.assertIn("before the link", run.verdict(True, BIND + LEASE + DESKTOP + GATEWAY))

    def test_no_lease_once_the_link_came_up_fails(self):
        self.assertIn("no lease", run.verdict(True, DESKTOP + BIND))

    def test_a_gateway_never_reached_fails(self):
        self.assertIn("gateway", run.verdict(True, DESKTOP + BIND + LEASE))

    def test_a_step_that_did_not_happen_fails(self):
        self.assertIn("did not happen", run.verdict(False, DESKTOP + BIND + LEASE + GATEWAY))

    def test_a_crash_fails_whatever_else_the_log_holds(self):
        self.assertIn("a crash", run.verdict(True, DESKTOP + BIND + LEASE + "[FATAL] stop\n"))


class Machine(unittest.TestCase):
    def test_the_drive_has_an_iommu_and_walks_the_steps(self):
        a = run.argv("img", "out")
        self.assertEqual(a[a.index("--qemu-arg=--lane") + 1], "--qemu-arg=iommu=intel")
        steps = a[a.index("--steps") + 1]
        self.assertTrue(os.path.isfile(steps))

    def test_the_link_is_down_from_the_start_and_up_only_after_the_desktop(self):
        lines = [l.strip() for l in open(run.STEPS) if l.strip() and not l.startswith("#")]
        self.assertEqual(lines[0], "link:net0:down")
        up = lines.index("link:net0:up")
        self.assertLess(lines.index("until:name=desktop_shell:1800"), up)
        self.assertLess(lines.index("shot:waiting"), up)
        self.assertEqual(lines[up + 1], "until:[DHCP] lease:300")


if __name__ == "__main__":
    unittest.main()
