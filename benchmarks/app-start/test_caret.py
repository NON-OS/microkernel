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
"""A page with a blinking text caret, against a fake guest on a virtual
clock: the page is timed at its first frame, not when GTK stops the caret
10 s after the last key, since a blink of a few dozen pixels is no change.

    python3 -m unittest benchmarks/app-start/test_caret.py"""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import walk  # noqa: E402

W, H = 64, 32


class Caret:
    """The old page until 1.0 s, then the new page with a 2 by 20 caret
    that blinks every 0.5 s until 11.0 s."""

    def __init__(self):
        self.t, self.sent = 0.0, []

    def now(self):
        return self.t

    def sleep(self, s):
        self.t += s

    def send(self, act, dims):
        self.sent.append(act)

    def frame(self):
        page = bytearray((b"\x10\x10\x10" if self.t < 1.0 else b"\xf0\xf0\xf0") * (W * H))
        if 1.0 <= self.t < 11.0 and int(self.t * 2) % 2:
            for y in range(4, 24):
                for x in (10, 11):
                    page[3 * (W * y + x):3 * (W * y + x) + 3] = b"\x00\x00\x00"
        return b"P6\n%d %d\n255\n" % (W, H) + bytes(page)


class CaretTest(unittest.TestCase):
    def test_a_blinking_caret_does_not_hold_the_page_back(self):
        steps = [{"click": [1, 1]}, {"wait": "change", "box": [0, 0, W, H], "settle": 2, "timeout": 30,
                                     "label": "page"}]
        figures, stopped = walk.run(Caret(), steps)
        self.assertIsNone(stopped)
        self.assertLess(figures[0][1], 1.6)


if __name__ == "__main__":
    unittest.main()
