#!/usr/bin/env python3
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

"""Holds the parsing and the cross-run median of reduce.py on fixed lines."""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import reduce  # noqa: E402

LINES = [
    "PROBE     p50       p95       p99       max       cycles",
    "syscall   300       320       400       9000",
    "ipc       5000      5200      7000      40000",
    "syscall   310       330       450       8000",
    "syscall   290       300       420       7000",
    "linux syscall  n=1000000 p50=152 p95=204 p99=234 max=372344 overhead=42 cycles",
    "linux pipe     n=100000 p50=3716 p95=5160 p99=6134 max=1581298 overhead=42 cycles",
    "yield     90        95        99        120",
    "[BENCH] 812 micro:sha3 iters=1024 p50=1 p95=2 p99=3 max=4 min_ns=uncalibrated",
]


class Reduce(unittest.TestCase):
    def test_pairs_and_medians(self):
        t = {e["row"]: e for e in reduce.reduce(reduce.parse(LINES))}
        self.assertEqual(t["O-K3"]["nonos"]["runs"], 3)
        self.assertEqual(t["O-K3"]["nonos"]["p50_cycles"], 300)
        self.assertEqual(t["O-K3"]["nonos"]["p99_cycles"], 420)
        self.assertEqual(t["O-K3"]["nonos"]["worst_p99_cycles"], 450)
        self.assertEqual(t["O-K3"]["linux"]["p99_cycles"], 234)
        self.assertEqual(t["O-K4"]["linux"]["p50_cycles"], 3716)
        self.assertEqual(t["O-K4"]["nonos"]["p50_cycles"], 5000)

    def test_missing_side_is_empty_not_invented(self):
        t = {e["row"]: e for e in reduce.reduce(reduce.parse(LINES))}
        self.assertEqual(t["O-K5"]["nonos"]["runs"], 0)
        self.assertIsNone(t["O-K5"]["linux"]["p50_cycles"])

    def test_yield_is_not_a_switch(self):
        t = {e["row"]: e for e in reduce.reduce(reduce.parse(LINES))}
        self.assertEqual(t["O-K5"]["nonos"]["probe"], "switch")
        self.assertEqual(t["O-K5"]["nonos"]["runs"], 0)
        lines = LINES + ["switch    700       750       800       900"]
        t = {e["row"]: e for e in reduce.reduce(reduce.parse(lines))}
        self.assertEqual(t["O-K5"]["nonos"]["p50_cycles"], 700)

    def test_even_count_takes_lower_middle(self):
        self.assertEqual(reduce.median([4, 1, 3, 2]), 2)


if __name__ == "__main__":
    unittest.main()
