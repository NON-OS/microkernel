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

"""A bench line is read as the Rust parser reads it: the figure of two
significant digits that bench::round writes, each name with its own unit,
and a run count that fits 32 bits."""

import unittest

from hwmatrix.report import ReportRefused, rows
from hwmatrix.test_report import full

GOOD = "bench mem-read 12000 MB/s 9"


def with_bench(line):
    return full().replace(GOOD, line)


class BenchLines(unittest.TestCase):
    def test_only_a_rounded_figure_with_its_own_unit_is_read(self):
        for line, good in [
            ("bench mem-read 23000 MB/s 9", True),
            ("bench mem-read 0 MB/s 1", True),
            ("bench tide-wave 99 tok/s 1", True),
            ("bench nvme-seq-read 120 MB/s 4294967295", True),
            ("bench mem-read 23456 MB/s 9", False),
            ("bench mem-read 123 MB/s 9", False),
            ("bench mem-read 012 MB/s 9", False),
            ("bench mem-read 120 tok/s 9", False),
            ("bench tide-wave 120 MB/s 9", False),
            ("bench mem-read 120 MB/s 0", False),
            ("bench mem-read 120 MB/s 4294967296", False),
        ]:
            text = with_bench(line)
            if good:
                self.assertTrue(list(rows(text)), line)
            else:
                with self.assertRaises(ReportRefused, msg=line) as e:
                    list(rows(text))
                self.assertEqual(e.exception.line, 13, line)


if __name__ == "__main__":
    unittest.main()
