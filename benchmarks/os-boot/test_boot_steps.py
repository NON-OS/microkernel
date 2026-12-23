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
"""The boot steps read from made-up serial logs, and the median line."""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from boot_steps import line, marks, reduce, steps  # noqa: E402

LOG = """[BENCH] 10 kernel_entry
noise
[BENCH] 40 vm_ready
[BENCH] 400 process_runtime_ready
[BENCH] 900 init_enter_userspace
[BENCH] 950 vm_ready
"""


class Steps(unittest.TestCase):
    def test_marks_in_order(self):
        self.assertEqual(marks(LOG)[:2], [(10, "kernel_entry"), (40, "vm_ready")])

    def test_steps_between_consecutive_marks_first_kept(self):
        s = steps(marks(LOG))
        self.assertEqual(s["kernel_entry -> vm_ready"], 30)
        self.assertEqual(s["process_runtime_ready -> init_enter_userspace"], 500)
        self.assertEqual(len(s), 4)

    def test_reduce_ranks_slowest_first_by_median(self):
        runs = [{"city_lit_s": t, "steps": {"a -> b": a, "b -> c": 5}} for t, a in ((8.0, 1), (9.0, 9), (10.0, 3))]
        median, ranked, unlit = reduce(runs)
        self.assertEqual((median, unlit), (9.0, 0))
        self.assertEqual(ranked, [("b -> c", 5), ("a -> b", 3)])
        self.assertEqual(line(median, ranked, 3, unlit), "BOOT: median 9.00 s over 3 runs; slowest step b -> c 5 ms")

    def test_a_boot_that_never_lit_fails(self):
        runs = [{"city_lit_s": 8.0, "steps": {}}, {"city_lit_s": None, "steps": {}}]
        median, ranked, unlit = reduce(runs)
        self.assertEqual(line(median, ranked, 2, unlit), "BOOT: FAIL 1 of 2 runs never lit")


if __name__ == "__main__":
    unittest.main()
