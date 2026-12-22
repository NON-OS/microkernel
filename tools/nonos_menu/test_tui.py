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

"""Every style the screen draws has its colours on a terminal of 256 and of
8, and the palette of a monochrome terminal is reverse and bold; a stand-in
for curses says which terminal it is."""

import unittest

from nonos_menu import sample
from nonos_menu.test_view import SCREENS
from nonos_menu.tui import STYLES_8, STYLES_256, keyname, palette
from nonos_menu.view import TextCanvas, render


class FakeCurses:
    A_REVERSE, A_UNDERLINE, A_BOLD, A_DIM, A_NORMAL = 1, 2, 4, 8, 0
    COLOR_BLACK, COLOR_RED, COLOR_GREEN, COLOR_YELLOW, COLOR_BLUE, COLOR_MAGENTA, COLOR_CYAN, COLOR_WHITE = range(8)
    KEY_UP, KEY_DOWN, KEY_LEFT, KEY_RIGHT, KEY_PPAGE, KEY_NPAGE, KEY_ENTER, KEY_BACKSPACE = range(259, 267)
    error = Exception

    def __init__(self, colors):
        self.COLORS = colors
        self.COLOR_PAIRS = 256 if colors >= 256 else 64
        self.pairs = {}

    def has_colors(self):
        return self.COLORS > 0

    def start_color(self):
        pass

    def use_default_colors(self):
        pass

    def init_pair(self, n, fg, bg):
        self.pairs[n] = (fg, bg)

    def color_pair(self, n):
        return n << 8


def drawn_styles():
    seen = set()
    makers = [make for make, *_ in SCREENS.values()]
    for overlay in ("help", "diff", "quit"):
        def m(overlay=overlay):
            model = sample.model()
            model.toggle("clock")
            model.overlay = overlay
            return model
        makers.append(m)
    for make in makers:
        cv = TextCanvas(160, 48)
        render(cv, make())
        seen |= {s for row in cv.styles for s in row}
    return seen


class Palette(unittest.TestCase):
    def test_every_drawn_style_has_its_colours_in_256_and_8(self):
        used = drawn_styles()
        self.assertTrue({"sel", "frame", "header", "key"} <= used)
        self.assertEqual(used - set(STYLES_256), set())
        self.assertEqual(used - set(STYLES_8), set())

    def test_the_brand_colours_on_a_terminal_of_256(self):
        fake = FakeCurses(256)
        attrs = palette(fake)
        sel = fake.pairs[attrs["sel"] >> 8 & 0xFF]
        self.assertEqual(sel, (234, 87), "ink on cyan #66FFFF for the selection")
        self.assertEqual(fake.pairs[attrs["frame"] >> 8 & 0xFF], (23, 234), "teal #2E5C5C frames on ink")

    def test_eight_colours_and_none(self):
        fake = FakeCurses(8)
        attrs = palette(fake)
        self.assertEqual(fake.pairs[attrs["sel"] >> 8 & 0xFF], (FakeCurses.COLOR_BLACK, FakeCurses.COLOR_CYAN))
        mono = palette(FakeCurses(0))
        self.assertEqual(mono["sel"], FakeCurses.A_REVERSE)
        self.assertTrue(mono["frame_on"] & FakeCurses.A_BOLD)

    def test_keys_reach_the_model_by_name(self):
        c = FakeCurses(8)
        self.assertEqual([keyname(c, k) for k in (c.KEY_UP, 9, 10, 27, 32, 127, ord("/"), ord("S"))],
                         ["up", "tab", "enter", "esc", "space", "backspace", "/", "S"])


if __name__ == "__main__":
    unittest.main()
