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
"""The energy counters of the host read, wrapped and set against the gate
timed runs, on a powercap tree and a serial log made for the test."""

import os
import tempfile
import time
import unittest

from . import energy
from .speed import SPEED


def zone(root, name, label, uj, wrap):
    d = os.path.join(root, name)
    os.makedirs(d, exist_ok=True)
    for f, v in (("name", label), ("energy_uj", uj), ("max_energy_range_uj", wrap)):
        with open(os.path.join(d, f), "w") as out:
            out.write(f"{v}\n")


class Energy(unittest.TestCase):
    def test_only_packages_count_and_a_wrap_is_undone(self):
        with tempfile.TemporaryDirectory() as root:
            zone(root, "intel-rapl:0", "package-0", 900, 1000)
            zone(root, "intel-rapl:0:0", "core", 5, 1000)
            zone(root, "intel-rapl:1", "psys", 5, 1000)
            pkgs = energy.packages(root)
            self.assertEqual([os.path.basename(os.path.dirname(p)) for p, _ in pkgs],
                             ["intel-rapl:0"])
            self.assertEqual(energy.read(pkgs), [900])
            self.assertEqual(energy.joules(pkgs, [900], [100]), 200 / 1e6, "wrapped once")
        self.assertEqual(energy.packages("/nonexistent"), [])
        self.assertIsNone(energy.read([("/nonexistent/energy_uj", 1)]))

    def test_a_timed_run_s_watts_span_the_gate_line_before_it(self):
        line = ("[TIDE-SPEED] class 4g coder-1.5b: prompt 512 tokens, first token 900 ms, "
                "600.00 tokens/s prompt; 128 tokens in 8000 ms, 16.00 tokens/s decode")
        w = energy.Watch("unused", [("e", 10**12)])
        w.samples = [(0.0, [0]), (1.0, [40_000_000]), (3.0, [140_000_000]), (5.0, [240_000_000])]
        w.lines = [(1.0, "[TIDE-GATE] class 4g holds"), (2.0, "[TIDE] nevl 0401"), (5.0, line)]
        self.assertEqual(energy.per_run(w, SPEED), {"4g coder-1.5b": 50.0})

    def test_the_watch_stamps_new_serial_lines(self):
        with tempfile.TemporaryDirectory() as d:
            serial = os.path.join(d, "serial.log")
            w = energy.Watch(serial, [], period=0.05)
            w.start()
            with open(serial, "w") as f:
                f.write("[TIDE-GATE] one\n")
            time.sleep(0.2)
            w.stop()
            self.assertEqual([l for _, l in w.lines], ["[TIDE-GATE] one"])
            path = os.path.join(d, "w.json")
            energy.keep(path, {"4g coder-1.5b": 50.0})
            self.assertEqual(energy.kept(path), {"4g coder-1.5b": 50.0})
            self.assertEqual(energy.kept(os.path.join(d, "none.json")), {})


if __name__ == "__main__":
    unittest.main()
