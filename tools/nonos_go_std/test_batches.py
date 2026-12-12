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
import unittest

from nonos_go_std import batches


def by_weight(weights, cap, broken=()):
    def fits(paths):
        if set(paths) & set(broken):
            return "does not build"
        return None if sum(weights[p] for p in paths) <= cap else "too large"
    return fits


class Plan(unittest.TestCase):
    def test_packages_fill_a_batch_in_order_then_start_the_next(self):
        w = {f"p{i:02}": 3 for i in range(10)}
        got, left = batches.plan(sorted(w), by_weight(w, 10), chunk=4)
        self.assertEqual(got, [["p00", "p01", "p02"], ["p03", "p04", "p05"], ["p06", "p07", "p08"], ["p09"]])
        self.assertEqual(left, [])

    def test_a_package_that_does_not_build_alone_is_left_out_with_the_reason(self):
        w = {"a": 1, "b": 1, "c": 20, "d": 1}
        got, left = batches.plan(["a", "b", "c", "d"], by_weight(w, 10, broken=("b",)), chunk=8)
        self.assertEqual(got, [["a"], ["d"]])
        self.assertEqual(left, [("b", "does not build"), ("c", "too large")])

    def test_every_package_is_placed_once(self):
        w = {f"q{i:03}": (i * 7) % 5 + 1 for i in range(60)}
        got, left = batches.plan(sorted(w), by_weight(w, 9))
        self.assertEqual([p for b in got for p in b], sorted(w))
        self.assertTrue(all(sum(w[p] for p in b) <= 9 for b in got))

    def test_batches_text_reads_back(self):
        b = [["archive/tar", "bufio"], ["strings"]]
        self.assertEqual(batches.read("# the batches\n" + batches.write(b)), b)


if __name__ == "__main__":
    unittest.main()
