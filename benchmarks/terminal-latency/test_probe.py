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
"""The probe against a machine that is not there: a fake QMP that draws the
box a fixed number of dumps after each key, so the timing, the misses,
the noise count and the box bounds are held without a booted image.

    python3 -m unittest benchmarks/terminal-latency/test_probe.py"""

import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import probe  # noqa: E402

W, H = 8, 4


def ppm(lit):
    px = bytearray(W * H * 3)
    if lit:
        px[3 * (W * 1 + 2):3 * (W * 1 + 2) + 3] = b"\xff\xff\xff"
    return b"P6\n%d %d\n255\n" % (W, H) + bytes(px)


class FakeQmp:
    """Each key toggles the cell at (2, 1) `lag` dumps later; `blink` makes
    the cell toggle every dump with no key; `deaf` ignores keys."""

    def __init__(self, lag=2, blink=False, deaf=False):
        self.lit, self.pending, self.lag, self.blink, self.deaf = False, None, lag, blink, deaf

    def cmd(self, name, **args):
        if name == "send-key" and not self.deaf:
            self.pending = self.lag
        if name == "screendump":
            if self.blink:
                self.lit = not self.lit
            elif self.pending is not None:
                self.pending -= 1
                if self.pending < 0:
                    self.lit, self.pending = not self.lit, None
            with open(args["filename"], "wb") as f:
                f.write(ppm(self.lit))
        return {"return": {}}


class Probe(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.path = os.path.join(self.dir.name, "f.ppm")

    def tearDown(self):
        self.dir.cleanup()

    def line(self, q, keys=10):
        return probe.measure(q, self.path, (2, 1, 1, 1), keys=keys, timeout=0.05, gap=0)

    def test_every_key_seen_and_no_noise(self):
        l = self.line(FakeQmp())
        self.assertIn("n=10 missed=0", l)
        self.assertIn("noise=0/20", l)

    def test_a_deaf_terminal_is_missed_not_fast(self):
        self.assertIn("n=0 missed=10", self.line(FakeQmp(deaf=True), keys=10))

    def test_a_blinking_box_is_counted_as_noise(self):
        # A box that flips on every dump differs from the first on every other.
        self.assertIn("noise=10/20", self.line(FakeQmp(blink=True), keys=2))

    def test_box_outside_the_frame_is_refused(self):
        with self.assertRaises(ValueError):
            probe.region(ppm(False), (7, 0, 2, 1))
        for bad in ("1,2,3", "1,2,0,4", "-1,0,1,1", "a,b,c,d"):
            with self.assertRaises(ValueError):
                probe.parse_box(bad)

    def test_spread_ranks(self):
        self.assertEqual(probe.spread([5.0, 1.0, 3.0]), (3.0, 5.0))
        self.assertEqual(probe.spread([]), (0.0, 0.0))


if __name__ == "__main__":
    unittest.main()
