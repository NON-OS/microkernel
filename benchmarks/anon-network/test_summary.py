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
"""The ranks of the CMP-NET table over ten fetches, where the p90 index
rule and the median part: the p50 is the sixth value and the p90 the
tenth, and the range runs from the least rate to the greatest.

    python3 -m unittest benchmarks/anon-network/test_summary.py"""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import summary  # noqa: E402


class Ranks(unittest.TestCase):
    def test_ten_fetches_give_the_sixth_and_tenth(self):
        lines = [f"NET nym fetch ttfb_ms={ms}.0 mib_s={ms / 100:.3f} bytes=9" for ms in range(1000, 0, -100)]
        self.assertIn("| nym | none | 600 / 1000 | 6.0 (1.0-10.0) | 10 | 0 |", summary.table(lines))

    def test_a_failure_after_the_client_word_counts(self):
        t = summary.table(["NET nym bootstrap_s=4.00", "NET nym bootstrap FAIL exit 1", "NET nym fetch FAIL"])
        self.assertIn("| nym | 4.0 (4.0-4.0) | none | none | 0 | 2 |", t)


if __name__ == "__main__":
    unittest.main()
