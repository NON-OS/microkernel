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
"""A .phpt reads as run-tests.php reads it, and its expectation becomes the
text or the pattern php-test holds the output to: sections keep their line
ends, FILE stops at ===DONE===, a file without --TEST-- or with a section
twice is malformed, EXPECTF is quoted as preg_quote quotes and its codes
replaced as expectf_to_regex replaces them."""

import re
import unittest

from nonos_php import phpt

TEST = b"--TEST--\nname\n--FILE--\n<?php\necho 1;\n?>\n===DONE===\nafter\n--EXPECT--\n1\r\n\n"


class Sections(unittest.TestCase):
    def test_sections_keep_their_lines(self):
        secs = phpt.sections(TEST)
        self.assertEqual(secs["TEST"], b"name\n")
        self.assertEqual(secs["FILE"], b"<?php\necho 1;\n?>\n===DONE===\n")
        self.assertEqual(secs["EXPECT"], b"1\r\n\n")

    def test_the_rest_of_a_head_line_is_dropped(self):
        self.assertEqual(phpt.sections(b"--TEST-- x\nn\n--FILE--  y\nz")["FILE"], b"z")

    def test_malformed(self):
        for data in (b"<?php\n" + TEST, b"--TEST--\na\n--FILE--\nb\n--FILE--\nc\n"):
            with self.assertRaises(phpt.Malformed, msg=data):
                phpt.sections(data)

    def test_an_empty_section_may_come_again(self):
        self.assertEqual(phpt.sections(b"--TEST--\n--TEST--\nn\n")["TEST"], b"n\n")


class Expectation(unittest.TestCase):
    def test_expect_is_trimmed_with_line_ends_made_one(self):
        self.assertEqual(phpt.expectation({"EXPECT": b"\0 a\r\nb \t\n\x0b"}), ("EXPECT", b"a\nb"))

    def test_one_expectation_alone(self):
        for secs in ({}, {"EXPECT": b"a", "EXPECTF": b"a"}):
            with self.assertRaises(phpt.Malformed):
                phpt.expectation(secs)

    def test_regex_is_kept(self):
        self.assertEqual(phpt.expectation({"EXPECTREGEX": b" a.*b\n"}), ("RE", b"a.*b"))

    def test_expectf_quotes_and_replaces(self):
        kind, pattern = phpt.expectation({"EXPECTF": b"Warning: %s in %s on line %d\n(1.5)\n"})
        self.assertEqual(kind, "RE")
        self.assertEqual(pattern, b"Warning\\: [^\\r\\n]+ in [^\\r\\n]+ on line \\d+\n\\(1\\.5\\)")
        whole = re.compile(b"^" + pattern + b"$", re.S)
        self.assertTrue(whole.match(b"Warning: x y in /t/a.php on line 12\n(1.5)"))
        self.assertFalse(whole.match(b"Warning: x in a on line 12\n(1.5)!"))

    def test_expectf_raw_parts_and_codes(self):
        self.assertEqual(phpt.expectf_to_regex(b"a.%r(b|c)+%r.%a%0%e"),
                         b"a\\.((b|c)+)\\..+\\x00\\/")
        self.assertEqual(phpt.expectf_to_regex(b"%r.%x"), b"%r\\.[0-9a-fA-F]+")

    def test_preg_quote(self):
        self.assertEqual(phpt.preg_quote(b"a/b#c\0d-e:f"), b"a\\/b\\#c\\000d\\-e\\:f")
        self.assertEqual(phpt.preg_quote(b"%s%"), b"%s%")


if __name__ == "__main__":
    unittest.main()
