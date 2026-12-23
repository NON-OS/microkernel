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
"""The probe at its edges: a box past the bottom of the frame is refused,
a terminal that draws in the very next dump is still timed because the
box is read before the key, the keys alternate a letter and backspace,
and the ranks over twenty figures are the eleventh and the nineteenth.

    python3 -m unittest benchmarks/terminal-latency/test_edges.py"""

import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import probe  # noqa: E402
from test_probe import FakeQmp, ppm  # noqa: E402


class Keys(FakeQmp):
    """A FakeQmp that keeps the key of each send-key."""

    def __init__(self, **kw):
        super().__init__(**kw)
        self.keys = []

    def cmd(self, name, **args):
        if name == "send-key":
            self.keys.append(args["keys"][0]["data"])
        return super().cmd(name, **args)


class Edges(unittest.TestCase):
    def line(self, q):
        with tempfile.TemporaryDirectory() as d:
            return probe.measure(q, os.path.join(d, "f.ppm"), (2, 1, 1, 1), keys=4, timeout=0.05, gap=0)

    def test_a_box_past_the_bottom_is_refused(self):
        with self.assertRaises(ValueError):
            probe.region(ppm(False), (0, 3, 1, 2))

    def test_a_draw_in_the_next_dump_is_timed(self):
        self.assertIn("n=4 missed=0", self.line(FakeQmp(lag=0)))

    def test_the_keys_alternate(self):
        q = Keys()
        self.line(q)
        self.assertEqual(q.keys[:4], ["a", "backspace", "a", "backspace"])

    def test_twenty_figures_rank_eleventh_and_nineteenth(self):
        self.assertEqual(probe.spread([float(v) for v in range(20, 0, -1)]), (11.0, 19.0))


if __name__ == "__main__":
    unittest.main()
