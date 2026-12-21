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
"""The O-K probes as this harness runs them: the guest and the host take the
same probes and samples, and the table is os-latency/reduce.py over the
lines of each system, never pooled across systems.

    python3 -m unittest benchmarks/kernel-latency/test_oslat.py"""

import os
import re
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import oslat  # noqa: E402


def line(probe, p50, p99):
    return f"linux {probe:<8} n=100 p50={p50} p95={p99} p99={p99} max={p99 + 1} overhead=20 cycles"


class OsLat(unittest.TestCase):
    def test_guest_runs_the_probes_the_host_runs(self):
        with open(os.path.join(HERE, "src", "guest_oslat.rs")) as f:
            rust = f.read()
        pairs = re.findall(r'\("(\w+)", ([\d_]+)\)', rust.split("pub const PROBES", 1)[1].split("];", 1)[0])
        self.assertEqual([(p, int(n.replace("_", ""))) for p, n in pairs], list(oslat.PROBES))

    def test_each_system_is_reduced_alone(self):
        logs = [("Linux, host", line("syscall", 100, 300)),
                ("Linux, host", line("syscall", 120, 400) + "\nLINUX oslat pipe: FAIL exit 1"),
                ("Linux, KVM guest", line("syscall", 500, 900))]
        t = oslat.table(logs)
        self.assertIn("| Linux, host | O-K3 | syscall | 2 | 100 | 300 | 400 |", t)
        self.assertIn("| Linux, KVM guest | O-K3 | syscall | 1 | 500 | 900 | 900 |", t)
        self.assertNotIn("pipe", t)

    def test_nothing_measured_gives_only_the_heading(self):
        self.assertEqual(oslat.table([("Linux, host", "no probe lines\n")]).count("\n"), 2)


if __name__ == "__main__":
    unittest.main()
