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

"""glide: moves the pointer along an arc, and abs: still jumps: a glide
starts where the pointer was, ends exactly on its point, eases out of rest
and into it, bows to one side and takes longer for a longer reach; a step
with a bad point is refused."""

import math
import sys
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from nonos_drive import glide  # noqa: E402


class Pointer:
    """A machine that keeps the pointer's place, as QMP is given it."""


def steps(q, arg, smooth):
    sent = []
    with mock.patch.object(glide.time, "sleep"):
        glide.glide(q, arg, smooth, lambda _q, *xy: sent.append(xy))
    return sent


class Glide(unittest.TestCase):
    def test_a_glide_eases_bows_and_lands_on_its_point(self):
        points = glide.path((100, 100), (1100, 100), 500)
        self.assertEqual(len(points), 60)
        self.assertEqual(points[-1], (1100, 100))
        gaps = [math.dist(a, b) for a, b in zip([(100, 100)] + points, points)]
        middle = max(gaps)
        self.assertLess(gaps[0], middle / 8)
        self.assertLess(gaps[-1], middle / 8)
        self.assertTrue(len(gaps) // 3 <= gaps.index(middle) <= 2 * len(gaps) // 3)
        bow = max(abs(y - 100) for _, y in points)
        self.assertGreater(bow, 25)
        self.assertLess(bow, 60)

    def test_a_long_reach_goes_past_and_comes_back(self):
        start, end = (100, 500), (1500, 500)
        points = glide.reach(start, end, 600)
        self.assertEqual(len(points), len(glide.path(start, end, 600)))
        self.assertEqual(points[-1], end)
        furthest = max(x for x, _ in points)
        self.assertGreater(furthest, end[0], "past the point")
        self.assertLessEqual(furthest, end[0] + glide.OVERSHOOT_MAX)
        short = glide.reach((100, 500), (300, 500), 300)
        self.assertEqual(short, glide.path((100, 500), (300, 500), 300), "a short reach lands")
        self.assertLessEqual(max(x for x, _ in short), 300)

    def test_ease_is_still_at_both_ends(self):
        self.assertEqual(glide.ease(0), 0)
        self.assertEqual(glide.ease(1), 1)
        self.assertAlmostEqual(glide.ease(0.5), 0.5)
        self.assertLess(glide.ease(0.05), 0.002)

    def test_a_longer_reach_takes_longer(self):
        near = glide.duration((0, 0), (10, 0))
        far = glide.duration((0, 0), (1800, 900))
        self.assertGreaterEqual(near, glide.SHORTEST_MS)
        self.assertEqual(glide.duration((5, 5), (5, 5)), glide.SHORTEST_MS)
        self.assertGreater(far, near + 300)
        self.assertLess(far, 1000)

    def test_a_glide_starts_where_the_pointer_was(self):
        q = Pointer()
        self.assertEqual(steps(q, "200,300", False), [(200, 300)])
        sent = steps(q, "1000,700:250", True)
        self.assertEqual(len(sent), 30)
        self.assertEqual(sent[-1], (1000, 700))
        self.assertLess(math.dist(sent[0], (200, 300)), 10)
        far = round(glide.duration((1000, 700), (1900, 80)) * glide.RATE / 1000)
        self.assertEqual(len(steps(q, "1900,80", True)), far)

    def test_abs_jumps_and_a_first_glide_jumps(self):
        self.assertEqual(steps(Pointer(), "640,360", True), [(640, 360)])
        q = Pointer()
        steps(q, "10,10", False)
        self.assertEqual(steps(q, "900,900", False), [(900, 900)])

    def test_the_grid_is_kept_and_a_change_of_grid_jumps(self):
        q = Pointer()
        steps(q, "10,10,3840,2160", False)
        sent = steps(q, "3000,2000,3840,2160:100", True)
        self.assertEqual(sent[-1], (3000, 2000, 3840, 2160))
        self.assertEqual(len(sent), 12)
        self.assertEqual(steps(q, "50,50:100", True), [(50, 50)])

    def test_a_bad_point_is_refused(self):
        for arg, smooth in (("1", True), ("1,2,3", True), ("1,2,3,4,5", False),
                            ("1,2:100", False), ("a,b", True)):
            with self.subTest(arg=arg), self.assertRaises(ValueError):
                steps(Pointer(), arg, smooth)


if __name__ == "__main__":
    unittest.main()
