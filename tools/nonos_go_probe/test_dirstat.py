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
"""The total of a tree the file service of the probe gives: every file and
directory below a directory, no sibling that shares its prefix, and a walk
that stops at the bound of the service says so."""

import struct
import unittest
from unittest import mock

from nonos_go_probe import paths, wire
from nonos_go_probe.storecase import Store, named


def total(reply):
    return struct.unpack("<IIQI", reply)


class Dirstat(Store):
    def test_a_total_is_every_name_below_the_directory(self):
        for path, body in (("/d/a", b"12"), ("/d/sub/b", b"345"), ("/d2/c", b"6"), ("/e", b"")):
            self.put(path, body)
        status, reply = self.ask(wire.DIRSTAT, named("/d"))
        self.assertEqual((status, total(reply)), (0, (2, 1, 5, 0)))

    def test_a_walk_past_the_bound_stops_and_says_so(self):
        for i in range(4):
            self.put(f"/d/{i}", b"")
        with mock.patch.object(paths, "MAX_NODES", 3):
            files, dirs, _, stopped = total(self.ask(wire.DIRSTAT, named("/d"))[1])
        self.assertEqual((files + dirs, stopped), (3, 1))
        with mock.patch.object(paths, "MAX_NODES", 4):
            self.assertEqual(total(self.ask(wire.DIRSTAT, named("/d"))[1])[3], 0)


if __name__ == "__main__":
    unittest.main()
