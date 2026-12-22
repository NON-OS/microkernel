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
"""The walk against a fake guest on a virtual clock: a screen that turns
at set times, the actions it is sent kept in order. A wait ends at the
first frame of the picture it waited for, a picture still changing is not
taken, and a timeout stops the walk at its step.

    python3 -m unittest benchmarks/app-start/test_walk.py"""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import run  # noqa: E402
import walk  # noqa: E402


def ppm(colour, w=4, h=2):
    return b"P6\n%d %d\n255\n" % (w, h) + bytes(colour) * (w * h)


class Fake:
    """A guest whose screen is the last of `screens` [(from_s, rgb)] begun."""

    def __init__(self, screens):
        self.t, self.screens, self.sent = 0.0, screens, []

    def now(self):
        return self.t

    def sleep(self, s):
        self.t += s

    def frame(self):
        return ppm([rgb for at, rgb in self.screens if at <= self.t + 1e-9][-1])

    def send(self, act, dims):
        self.sent.append(act)


class Walk(unittest.TestCase):
    def test_a_pixel_wait_ends_on_its_first_frame(self):
        g = Fake([(0, (0, 0, 0)), (2.0, (250, 250, 251))])
        steps = [{"wait": "pixel", "at": [1, 1], "rgb": "fafafb", "timeout": 10, "label": "boot"}]
        figures, stopped = walk.run(g, steps)
        self.assertIsNone(stopped)
        self.assertAlmostEqual(figures[0][1], 2.0, places=5)

    def test_a_change_counts_from_its_first_settled_frame(self):
        # After the click the screen flickers, then holds from 1.5 s.
        g = Fake([(0, (9, 9, 9)), (1.0, (1, 1, 1)), (1.2, (2, 2, 2)), (1.5, (3, 3, 3))])
        steps = [{"click": [3, 1]}, {"wait": "change", "box": [0, 0, 4, 2], "settle": 0.5, "timeout": 10,
                                     "still": 0, "label": "page"}]
        figures, stopped = walk.run(g, steps)
        self.assertEqual(g.sent, [(3, 1)])
        self.assertAlmostEqual(figures[0][1], 1.5, places=5)

    def test_a_button_is_found_by_its_colour_and_pressed(self):
        # Grey, then the accent blue of a button from 1.0 s, a shade off.
        g = Fake([(0, (90, 90, 90)), (1.0, (0x38, 0x80, 0xE0))])
        steps = [{"press": "3584e4", "box": [0, 0, 4, 2], "min": 6, "timeout": 5, "label": "button"}]
        figures, stopped = walk.run(g, steps)
        self.assertIsNone(stopped)
        self.assertAlmostEqual(figures[0][1], 1.0, places=5)
        self.assertEqual(g.sent, [(1, 0)])

    def test_a_page_counts_only_once_its_title_is_new(self):
        # Row 0 is the title, row 1 the body: the body moves at 1.0 s while
        # the old title still shows, and the new title comes at 2.0 s.
        class Paged(Fake):
            def frame(self):
                title, body = [s for at, s in self.screens if at <= self.t + 1e-9][-1]
                return b"P6\n4 2\n255\n" + bytes(title) * 4 + bytes(body) * 4

        g = Paged([(0, ((1, 1, 1), (5, 5, 5))), (1.0, ((1, 1, 1), (6, 6, 6))), (2.0, ((2, 2, 2), (6, 6, 6)))])
        steps = [{"click": [3, 1]}, {"wait": "change", "box": [0, 0, 4, 2], "title": [0, 0, 4, 1], "settle": 0.5,
                                     "timeout": 10, "still": 0, "label": "page"}]
        figures, _ = walk.run(g, steps)
        self.assertAlmostEqual(figures[0][1], 2.0, places=5)

    def test_a_timeout_stops_the_walk_at_its_step(self):
        g = Fake([(0, (0, 0, 0))])
        steps = [{"type": "ab1"}, {"wait": "change", "box": [0, 0, 4, 2], "settle": 0.5, "timeout": 1},
                 {"key": "ret"}]
        figures, stopped = walk.run(g, steps)
        self.assertEqual((figures, stopped), ([], 1))
        self.assertEqual(g.sent, [["a"], ["b"], ["1"]])

    def test_the_table_keeps_walk_order_and_counts_stops(self):
        runs = [([("boot", 30.0), ("page", 1.0)], []), ([("boot", 20.0)], ["setup stopped at step 4"]),
                ([("boot", 40.0), ("page", 3.0)], [])]
        t = run.table(runs, 3)
        self.assertIn("| boot | 3 of 3 | 30.00 (20.00-40.00) |\n| page | 2 of 3 | 3.00 (1.00-3.00) |", t)
        self.assertIn("- repetition 2: setup stopped at step 4", t)

    def test_an_application_is_timed_from_return_to_its_held_window(self):
        steps = walk.app("Text Editor", "text editor")
        self.assertEqual([s.get("key") for s in steps if "key" in s], ["meta_l", "ret", "alt+f4"])
        self.assertEqual([s["label"] for s in steps if "label" in s], ["Text Editor start"])
        self.assertEqual(steps[steps.index({"key": "ret"}) + 1]["label"], "Text Editor start")

    def test_only_keys_qemu_names_are_typed(self):
        self.assertEqual(walk.keys("a b.c-1"), [["a"], ["spc"], ["b"], ["dot"], ["c"], ["minus"], ["1"]])
        for bad in ("A", "é", "!"):
            with self.assertRaises(ValueError):
                walk.keys(bad)


if __name__ == "__main__":
    unittest.main()
