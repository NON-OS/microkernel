# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The pages on the components of this tree, not on the sample."""

import os
import unittest

from nonos_config.catalogue import read
from nonos_menu.app import App
from nonos_menu.canvas import Canvas
from nonos_menu.draw import screen
from nonos_menu.loop import press
from nonos_menu.pages.components import rows

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


class Tree(unittest.TestCase):
    def test_no_sentence_of_the_tree_is_cut_at_any_size(self):
        cat = read(ROOT)
        for size in ((80, 24), (120, 36), (160, 48)):
            a = App(cat, ROOT, path=os.path.join(ROOT, "no-such-file"), names=lambda: [])
            press(a, "3")
            press(a, "end")
            press(a, "enter")                      # the closed group
            count = len(rows(a))
            for at in range(1, count, 5):
                a.at["components"] = at
                cv = Canvas(*size)
                screen(cv, a)
                self.assertFalse([l for l in cv.lines() if "\u2026" in l], size)


if __name__ == "__main__":
    unittest.main()
