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
"""The walk and the screen readers at their edges, on a virtual clock: the
frame before an action is read before it is sent, a retry is judged from
the frame it is sent on, a pixel is found by its row width, a button by
its least pixel count and at its place on the whole screen, and a change
of exactly `still` pixels is none.

    python3 -m unittest benchmarks/app-start/test_edges.py"""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import screen  # noqa: E402
import walk  # noqa: E402
from test_walk import Fake  # noqa: E402

PAGE = {"wait": "change", "box": [0, 0, 4, 2], "settle": 0.5, "timeout": 2, "still": 0, "label": "page"}
GREY, BLUE = b"\x10\x10\x10", bytes.fromhex("3584e4")


def paint(at, w=4, h=2):
    """A `w` by `h` grey screendump, blue at each (x, y) of `at`."""
    px = [BLUE if (x, y) in at else GREY for y in range(h) for x in range(w)]
    return b"P6\n%d %d\n255\n" % (w, h) + b"".join(px)


class Still(Fake):
    """A guest whose screen is `shot` whatever the time."""

    def __init__(self, shot):
        super().__init__([])
        self.shot = shot

    def frame(self):
        return self.shot


class Instant(Fake):
    """A page that is drawn the moment the action is sent."""

    def send(self, act, dims):
        super().send(act, dims)
        self.screens = self.screens + [(self.t, (7, 7, 7))]


class Edges(unittest.TestCase):
    def test_a_page_drawn_at_once_is_still_a_change(self):
        figures, stopped = walk.run(Instant([(0, (1, 1, 1))]), [{"click": [1, 1]}, PAGE])
        self.assertEqual((figures, stopped), ([("page", 0.0)], None))

    def test_a_retry_is_judged_from_the_frame_it_is_sent_on(self):
        # The screen turns late in the first wait, not by the click, and
        # holds: the click sent again changes nothing, so no page came.
        g = Fake([(0, (1, 1, 1)), (1.9, (2, 2, 2))])
        self.assertEqual(walk.run(g, [{"click": [1, 1]}, dict(PAGE, retry=1)]), ([], 1))

    def test_a_pixel_is_found_by_the_row_width(self):
        step = {"wait": "pixel", "at": [1, 1], "rgb": "3584e4", "timeout": 1, "label": "p"}
        self.assertEqual(walk.run(Still(paint({(1, 1)})), [step]), ([("p", 0.0)], None))

    def test_a_button_needs_its_least_pixels_and_is_clicked_on_the_screen(self):
        press = {"press": "3584e4", "box": [2, 0, 2, 2], "min": 3, "timeout": 1}
        self.assertEqual(walk.run(Still(paint({(2, 0), (3, 0)})), [press]), ([], 0))
        g = Still(paint({(2, 0), (3, 0), (3, 1)}))
        self.assertEqual(walk.run(g, [press]), ([], None))
        self.assertEqual(g.sent, [(2, 0)])

    def test_still_pixels_changed_are_no_change(self):
        a, b = paint(set()), paint({(0, 0)})
        self.assertFalse(screen.differs(a, b, [0, 0, 4, 2], still=1))
        self.assertTrue(screen.differs(a, paint({(0, 0), (1, 0)}), [0, 0, 4, 2], still=1))


if __name__ == "__main__":
    unittest.main()
