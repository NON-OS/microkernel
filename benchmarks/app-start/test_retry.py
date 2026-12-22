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
"""The walk when an action is lost or a window may not be there, against a
fake guest on a virtual clock: a wait with a retry sends the action again
and its figure is labelled apart, never mixed with a clean one; an
optional wait that times out lets the walk go on.

    python3 -m unittest benchmarks/app-start/test_retry.py"""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import walk  # noqa: E402
from test_walk import Fake  # noqa: E402


class Lossy(Fake):
    """The screen turns only on the second click, as when the first one
    reached a page that was still loading."""

    def send(self, act, dims):
        super().send(act, dims)
        if len(self.sent) == 2:
            self.screens = self.screens + [(self.t + 0.3, (7, 7, 7))]


PAGE = {"wait": "change", "box": [0, 0, 4, 2], "settle": 0.5, "timeout": 2, "still": 0, "label": "page"}


class Retry(unittest.TestCase):
    def test_a_lost_click_is_sent_again_and_labelled_apart(self):
        g = Lossy([(0, (1, 1, 1))])
        figures, stopped = walk.run(g, [{"click": [1, 1]}, dict(PAGE, retry=1)])
        self.assertIsNone(stopped)
        self.assertEqual(g.sent, [(1, 1), (1, 1)])
        self.assertEqual(figures[0][0], "page, sent again")
        self.assertAlmostEqual(figures[0][1], 0.3, places=5)

    def test_without_a_retry_the_walk_stops(self):
        figures, stopped = walk.run(Lossy([(0, (1, 1, 1))]), [{"click": [1, 1]}, PAGE])
        self.assertEqual((figures, stopped), ([], 1))

    def test_an_optional_wait_lets_the_walk_go_on(self):
        g = Fake([(0, (1, 1, 1))])
        steps = [{"key": "alt+f4"}, dict(PAGE, optional=True, label="none"), {"key": "ret"}]
        figures, stopped = walk.run(g, steps)
        self.assertEqual((figures, stopped), ([], None))
        self.assertEqual(g.sent, [["alt", "f4"], ["ret"]])


if __name__ == "__main__":
    unittest.main()
