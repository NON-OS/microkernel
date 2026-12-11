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
"""python3 -m unittest tools.bench_receive.test_store"""

import unittest

from .store import MAX_BYTES, size_ok, target


class Names(unittest.TestCase):
    def test_last_segment_names_the_file(self):
        self.assertEqual(target("/r", "/logs/hp-boot.txt").name, "hp-boot.txt")
        self.assertEqual(target("/r", "/a.png?x=1").name, "a.png")

    def test_nothing_leaves_the_directory(self):
        for p in ["/..", "/a/..", "/.hidden", "/", "", "/a b", "/a%2f..", "/" + "x" * 129, "/../etc/passwd"]:
            got = target("/r", p)
            self.assertTrue(got is None or got.parent.as_posix() == "/r", p)
            self.assertNotEqual(getattr(got, "name", ""), "..", p)

    def test_refused_names(self):
        for p in ["/..", "/.hidden", "/", "/a b", "/a%2f.."]:
            self.assertIsNone(target("/r", p), p)


class Lengths(unittest.TestCase):
    def test_bounds(self):
        self.assertTrue(size_ok("0"))
        self.assertTrue(size_ok(str(MAX_BYTES)))
        self.assertFalse(size_ok(str(MAX_BYTES + 1)))
        for bad in [None, "", "-1", "1e3", " 5"]:
            self.assertFalse(size_ok(bad), bad)


if __name__ == "__main__":
    unittest.main()
