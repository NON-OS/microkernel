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
"""The path operations of the file service of the probe, and the rules
particular to the service: a listing by prefix with its cap, and a rename that
replaces only when asked."""

import os
import struct
import unittest

from nonos_go_probe import paths, wire
from nonos_go_probe.storecase import Store, named


def entries(body):
    out = []
    while body:
        out.append(body[1:1 + body[0]].decode())
        body = body[1 + body[0]:]
    return out


class Listing(Store):
    def test_a_listing_is_every_name_that_starts_with_the_prefix(self):
        for path in ("/d/a", "/d/sub/b", "/d2/c", "/e"):
            self.put(path, b"")
        self.assertEqual(entries(self.ask(wire.LIST, named("/d"))[1]),
                         ["/d/", "/d/a", "/d/sub/", "/d/sub/b", "/d2/", "/d2/c"])

    def test_names_past_the_reply_are_left_out_and_noted(self):
        for i in range(700):
            self.put("/big/" + "n" * 90 + f"{i:04}", b"")
        got = entries(self.ask(wire.LIST, named("/big"))[1])
        self.assertLess(len(got), 701)
        self.assertLessEqual(sum(1 + len(n) for n in got), paths.MAX_LIST)
        self.assertEqual(len(self.notes), 1)
        self.assertIn("names past the 64 KiB reply are left out", self.notes[0])


class Changing(Store):
    def test_a_rename_onto_a_taken_name_needs_the_replace_byte(self):
        self.put("/a", b"new")
        self.put("/b", b"old")
        move = lambda more: self.ask(wire.RENAME, named("/a", named("/b", more)))[0]
        self.assertEqual(move(b""), wire.EEXIST)
        self.assertEqual(move(b"\x01"), 0)
        with open(self.dir.name + "/b", "rb") as f:
            self.assertEqual(f.read(), b"new")

    def test_no_replace_byte_moves_a_directory_onto_a_name_or_a_name_onto_one(self):
        self.put("/d/f", b"")
        self.put("/e/g", b"")
        self.put("/file", b"")
        move = lambda old, new: self.ask(wire.RENAME, named(old, named(new, b"\x01")))[0]
        self.assertEqual(move("/d", "/file"), wire.EEXIST)
        self.assertEqual(move("/file", "/d"), wire.EEXIST)
        self.assertEqual(move("/d", "/e"), wire.EEXIST)
        self.assertEqual(move("/d", "/moved"), 0)
        self.assertEqual(self.ask(wire.STAT, named("/moved/f"))[0], 0)

    def test_a_time_left_out_stays_and_the_other_is_set(self):
        self.put("/f", b"")
        omit = (1 << 64) - 1
        times = lambda: struct.unpack_from("<QQ", self.ask(wire.STAT, named("/f"))[1], 12)
        self.assertEqual(self.ask(wire.SETTIMES, named("/f", struct.pack("<QQ", 7000, 9000)))[0], 0)
        self.assertEqual(times(), (9000, 7000))
        self.assertEqual(self.ask(wire.SETTIMES, named("/f", struct.pack("<QQ", omit, 5000)))[0], 0)
        self.assertEqual(times(), (5000, 7000))
        self.assertEqual(self.ask(wire.SETTIMES, named("/f", struct.pack("<QQ", 8000, omit)))[0], 0)
        self.assertEqual(times(), (5000, 8000))
        self.assertEqual(self.ask(wire.SETTIMES, named("/f", bytes(15)))[0], wire.EINVAL)

    def test_mkdir_makes_the_parents_only_when_asked(self):
        self.assertEqual(self.ask(wire.MKDIR, named("/x/y"))[0], wire.ENOENT)
        self.assertEqual(self.ask(wire.MKDIR, named("/x/y", b"\x01"))[0], 0)
        self.assertEqual(self.ask(wire.MKDIR, named("/x/y"))[0], wire.EEXIST)
        self.assertEqual(self.ask(wire.RMDIR, named("/x"))[0], wire.ENOTEMPTY)
        self.assertEqual(self.ask(wire.UNLINK, named("/x/y"))[0], wire.EISDIR)
        self.assertEqual(self.ask(wire.RMDIR, named("/x/y"))[0], 0)

    def test_truncate_chmod_and_times_reach_the_file(self):
        self.put("/f", b"0123456789")
        self.assertEqual(self.ask(wire.TRUNCATE, named("/f", struct.pack("<Q", 4)))[0], 0)
        self.assertEqual(self.ask(wire.CHMOD, named("/f", struct.pack("<H", 0o444)))[0], 0)
        omit = (1 << 64) - 1
        self.assertEqual(self.ask(wire.SETTIMES, named("/f", struct.pack("<QQ", omit, 5000)))[0], 0)
        size, flags, mtime = struct.unpack_from("<QIQ", self.ask(wire.STAT, named("/f"))[1])
        self.assertEqual((size, flags, mtime), (4, 0, 5000))
        self.assertEqual(os.stat(self.dir.name + "/f").st_mode & 0o777, 0o444)

    def test_a_directory_reads_as_one(self):
        self.put("/d/f", b"x")
        size, flags = struct.unpack_from("<QI", self.ask(wire.STAT, named("/d"))[1])
        self.assertEqual((size, flags & 1), (0, 1))
        self.assertEqual(self.ask(wire.STAT, named("/none"))[0], wire.ENOENT)


if __name__ == "__main__":
    unittest.main()
