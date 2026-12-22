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

import json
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
                                     "label": "page"}]
        figures, stopped = walk.run(g, steps)
        self.assertEqual(g.sent, [(3, 1)])
        self.assertAlmostEqual(figures[0][1], 1.5, places=5)

    def test_a_timeout_stops_the_walk_at_its_step(self):
        g = Fake([(0, (0, 0, 0))])
        steps = [{"type": "ab1"}, {"wait": "change", "box": [0, 0, 4, 2], "settle": 0.5, "timeout": 1},
                 {"key": "ret"}]
        figures, stopped = walk.run(g, steps)
        self.assertEqual((figures, stopped), ([], 1))
        self.assertEqual(g.sent, [["a"], ["b"], ["1"]])

    def test_the_table_keeps_walk_order_and_counts_stops(self):
        runs = [([("boot", 30.0), ("page", 1.0)], None), ([("boot", 20.0)], 4), ([("boot", 40.0), ("page", 3.0)], None)]
        t = run.table(runs, 3)
        self.assertIn("| boot | 3 of 3 | 30.00 (20.00-40.00) |\n| page | 2 of 3 | 3.00 (1.00-3.00) |", t)
        self.assertIn("- repetition 2 stopped at step 4", t)

    def test_the_setup_walk_is_well_formed(self):
        with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "setup.json")) as f:
            steps = json.load(f)
        on = lambda x, y: 0 <= x < 1280 and 0 <= y < 800
        for i, s in enumerate(steps):
            if "wait" in s:
                self.assertGreater(s["timeout"], 0, i)
                if s["wait"] == "pixel":
                    self.assertTrue(on(*s["at"]) and len(bytes.fromhex(s["rgb"])) == 3, i)
                else:
                    x, y, w, h = s["box"]
                    self.assertTrue(w > 0 and h > 0 and on(x, y) and on(x + w - 1, y + h - 1) and s["settle"] > 0, i)
            elif "click" in s:
                self.assertTrue(on(*s["click"]), i)
            elif "type" in s:
                walk.keys(s["type"])
            else:
                self.assertTrue(s["key"] and all(k.replace("_", "").isalnum() for k in s["key"].split("+")), i)
        self.assertEqual(steps[0]["wait"], "pixel")
        self.assertTrue(any("label" in s for s in steps))

    def test_only_keys_qemu_names_are_typed(self):
        self.assertEqual(walk.keys("a b.c-1"), [["a"], ["spc"], ["b"], ["dot"], ["c"], ["minus"], ["1"]])
        for bad in ("A", "é", "!"):
            with self.assertRaises(ValueError):
                walk.keys(bad)


if __name__ == "__main__":
    unittest.main()
