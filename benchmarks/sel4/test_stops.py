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
"""The seL4 reader at its edges: every way the kernel says it stopped is
seen, as the line alone; a median that is true or false is no figure; and
the median of an even count of boots is the upper middle value, by the
index rule of the kernel latency figures.

    python3 -m unittest benchmarks/sel4/test_stops.py"""

import json
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import parse  # noqa: E402


def block(median):
    sets = [{"Benchmark": "b", "Results": [{"Median": median}]}]
    return f"{parse.START}\n{json.dumps(sets)}\n{parse.END}\n"


class Stops(unittest.TestCase):
    def test_every_stop_is_seen_as_the_line_alone(self):
        for line in ("Kernel init failed for some reason :(", "seL4 failed assertion 'x' at a.c:1 in function f",
                     "halting...", "Halting...", "seL4 called fail at a.c:1", "PCIDs not supported by the processor"):
            self.assertEqual(parse.stopped(f"Boot config\n  {line}  \n"), line)

    def test_a_true_or_false_median_is_no_figure(self):
        self.assertEqual(parse.results(block(True)), {})
        self.assertEqual(parse.results(block(7)), {("b", ""): 7})

    def test_the_median_of_two_boots_is_the_upper(self):
        t = parse.table([parse.results(block(110)), parse.results(block(130))])
        self.assertIn("| b | all | 2 of 2 | 130 (110-130) |", t)


if __name__ == "__main__":
    unittest.main()
