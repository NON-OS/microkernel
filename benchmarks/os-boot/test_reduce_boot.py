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

"""Holds the O-K2 verdict and the O-K6 figures of reduce_boot.py on made-up runs."""

import json
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import reduce_boot  # noqa: E402


def runs(d, lits, serial=None):
    os.makedirs(d, exist_ok=True)
    for i, x in enumerate(lits, 1):
        with open(os.path.join(d, f"boot-{i}.json"), "w", encoding="utf-8") as f:
            json.dump({"city_lit_s": x}, f)
        if serial:
            with open(os.path.join(d, f"boot-{i}.serial.log"), "w", encoding="utf-8") as f:
                f.write(serial)


class Reduce(unittest.TestCase):
    def test_both_kernels(self):
        with tempfile.TemporaryDirectory() as t:
            n, l = os.path.join(t, "n"), os.path.join(t, "l")
            runs(n, [9.0, 11.0, 10.0, 12.5, 8.0, 9.5, 10.5, 11.5, 9.2, 10.1])
            runs(l, [20.0, 21.0, 19.5], "city-session-up kernel=6.12.9\ncity-mem-in-use-kib 812345 total-kib 4012345\n")
            out = reduce_boot.reduce(n, l, 401234)
            self.assertEqual(out["O-K2"], "passed")
            self.assertEqual(out["nonos"]["median_s"], 10.0)
            self.assertEqual(out["nonos"]["max_s"], 12.5)
            self.assertEqual(out["linux"]["median_s"], 20.0)
            self.assertEqual(out["linux"]["mem_in_use_kib"], 812345)
            self.assertEqual(out["nonos"]["mem_in_use_kib"], 401234)

    def test_one_boot_over_15_s_or_never_lit_fails(self):
        with tempfile.TemporaryDirectory() as t:
            n, l = os.path.join(t, "n"), os.path.join(t, "l")
            runs(n, [9.0, 15.0])
            runs(l, [])
            self.assertEqual(reduce_boot.reduce(n, l, None)["O-K2"], "failing")
        with tempfile.TemporaryDirectory() as t:
            n, l = os.path.join(t, "n"), os.path.join(t, "l")
            runs(n, [9.0, None])
            runs(l, [])
            out = reduce_boot.reduce(n, l, None)
            self.assertEqual(out["O-K2"], "failing")
            self.assertEqual(out["nonos"]["never_lit"], ["boot-2.json"])
            self.assertEqual(out["nonos"]["median_s"], 9.0)

    def test_no_runs_and_no_memory_line_are_empty_not_invented(self):
        with tempfile.TemporaryDirectory() as t:
            n, l = os.path.join(t, "n"), os.path.join(t, "l")
            runs(n, [])
            runs(l, [5.0], "city-session-up kernel=x\n")
            out = reduce_boot.reduce(n, l, None)
            self.assertEqual(out["O-K2"], "failing")
            self.assertIsNone(out["linux"]["mem_in_use_kib"])

    def test_runs_sort_by_number_not_by_text(self):
        with tempfile.TemporaryDirectory() as t:
            n = os.path.join(t, "n")
            runs(n, [1.0] * 9 + [None])
            self.assertEqual([b for b, _ in reduce_boot.boots(n)][-1], "boot-10.json")


if __name__ == "__main__":
    unittest.main()
