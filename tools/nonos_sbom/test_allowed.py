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
"""Each licence of the bill against deny.toml's allow list: an OR needs one
allowed side, an AND every part, a WITH exception counts as one id, and an
expression that does not parse is refused, never read as allowed."""

import unittest

from nonos_sbom import allowed

ALLOW = {"MIT", "Apache-2.0", "Apache-2.0 WITH LLVM-exception", "ISC"}


class AllowedTests(unittest.TestCase):
    def test_one_allowed_side_of_an_or_is_enough(self):
        self.assertTrue(allowed.allowed("MIT OR GPL-3.0-only", ALLOW))

    def test_every_part_of_an_and_must_be_allowed(self):
        self.assertTrue(allowed.allowed("Apache-2.0 AND ISC", ALLOW))
        self.assertFalse(allowed.allowed("(MIT OR Apache-2.0) AND OFL-1.1", ALLOW))

    def test_the_slash_form_reads_as_or(self):
        self.assertTrue(allowed.allowed("MIT/Apache-2.0", ALLOW))

    def test_an_exception_counts_with_its_licence(self):
        self.assertTrue(allowed.allowed("Apache-2.0 WITH LLVM-exception", ALLOW))
        self.assertFalse(allowed.allowed("GPL-2.0-only WITH Classpath-exception-2.0", ALLOW))

    def test_a_broken_expression_is_refused(self):
        for bad in ("MIT OR", "(MIT", "MIT Apache-2.0", "AND MIT"):
            with self.assertRaises(allowed.ExprError):
                allowed.allowed(bad, ALLOW)

    def test_the_bill_names_each_refused_crate(self):
        bom = {"components": [
            {"name": "a", "version": "1", "licenses": [{"expression": "MIT"}]},
            {"name": "b", "version": "2", "licenses": [{"expression": "MPL-2.0"}]},
            {"name": "c", "version": "3", "licenses": [{"license": {"name": "LicenseRef-undeclared"}}]},
            {"name": "nixpkgs", "version": "x"}]}
        self.assertEqual(allowed.refused(bom, ALLOW), ["b 2: MPL-2.0", "c 3: LicenseRef-undeclared"])


if __name__ == "__main__":
    unittest.main()
