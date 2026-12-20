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
"""The release procedure reads the table and the holes ledger as a release
must: a row passes only by the word passed on every page that names it, and
a finding of high severity stays open until it is fixed in this tree."""

import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "nonos-ci"))

from release_procedure import holes, table  # noqa: E402

GATES = """| Row | Gate | Status | Evidence |
|---|---|---|---|
| S1 | builds | passed | main, image 9d6e |
| S2 | selftest | failing | lane timed out |
| A1 | std | passed in part | 502 of 504 |
"""
PART = """| Row | Gate | Area | Status |
|---|---|---|---|
| S1 | builds | release | open |
| S2 | selftest | release | passed: main abc |
| R-1 | a row | release | passed: main abc |
"""
LEDGER = """| id | where | attacker | severity | status | evidence |
|---|---|---|---|---|---|
| H-01 | a | b | high | fixed | t |
| H-02 | a | b | high (once the device is up) | open | t |
| H-03 | a | b | medium-high | open | t |
| H-04 | a | b | critical (by a driver) | fix pending: the test is ready | t |
| H-05 | a | b | high | fixed in part | t |
| H-06 | a | b | high | closed, no change needed | t |
| H-07 | a | b | low | open | t |
"""


class Table(unittest.TestCase):
    def test_columns_are_found_by_name_in_either_layout(self):
        self.assertEqual(table.rows_of(PART)[0], ("S1", "open"))
        self.assertEqual([r for r, _ in table.rows_of(GATES)], ["S1", "S2", "A1"])

    def test_passed_in_part_and_failing_are_not_passed(self):
        self.assertTrue(table.passed("passed: main abc"))
        self.assertFalse(table.passed("passed in part"))
        self.assertFalse(table.passed("failing"))
        self.assertFalse(table.passed("open, passed once"))

    def test_a_row_open_on_one_page_is_not_passed(self):
        with tempfile.TemporaryDirectory() as root:
            for name, body in (("gates.md", GATES), ("part.md", PART)):
                with open(os.path.join(root, name), "w") as f:
                    f.write(body)
            rows, pages = table.read(root, ("*.md",))
        self.assertEqual(len(pages), 2)
        self.assertEqual(rows, {"S1": False, "S2": False, "A1": False, "R-1": True})


class Ledger(unittest.TestCase):
    def test_open_high_counts_pending_and_part_fixes(self):
        self.assertEqual(holes.open_high(LEDGER), ["H-02", "H-04", "H-05"])

    def test_medium_high_is_not_high(self):
        self.assertFalse(holes.high("medium-high (whole machine)"))
        self.assertTrue(holes.high("critical (by a driver)"))

    def test_a_table_without_severity_is_not_read(self):
        self.assertEqual(holes.open_high(PART), [])


if __name__ == "__main__":
    unittest.main()
