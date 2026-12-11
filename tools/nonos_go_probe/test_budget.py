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
"""What the store lets its clients hold, as the file service of the probe
keeps to it: names, handles and bytes, each refused ENOSPC past its bound."""

import struct
import unittest
from unittest import mock

from nonos_go_probe import budget, wire
from nonos_go_probe.storecase import PID, Store, named


class Bounds(Store):
    def few(self, **bounds):
        for name, n in bounds.items():
            patch = mock.patch.object(budget, name, n)
            patch.start()
            self.addCleanup(patch.stop)

    def test_one_process_makes_so_many_names_and_an_unlink_gives_one_back(self):
        self.few(NAMES_PER_OWNER=2)
        self.assertGreater(self.open("/a", 1), 0)
        self.assertEqual(self.ask(wire.MKDIR, named("/d"))[0], 0)
        self.assertEqual(self.open("/b", 1), wire.ENOSPC)
        self.assertEqual(self.ask(wire.MKDIR, named("/e"))[0], wire.ENOSPC)
        self.assertGreater(self.open("/b", 1, pid=PID + 1), 0)
        self.assertGreater(self.open("/a", 0), 0)
        self.assertEqual(self.ask(wire.UNLINK, named("/a"))[0], 0)
        self.assertGreater(self.open("/c", 1), 0)
        self.assertEqual(self.ask(wire.RMDIR, named("/d"))[0], 0)
        self.assertEqual(self.ask(wire.MKDIR, named("/x/y", b"\x01"))[0], wire.ENOSPC)
        self.assertEqual(self.ask(wire.MKDIR, named("/x", b"\x01"))[0], 0)

    def test_the_store_holds_so_many_names_with_those_it_started_with(self):
        self.put("/seed", b"")
        self.vfs.budget.seed = 1
        self.few(MAX_FILES=2)
        self.assertGreater(self.open("/a", 1), 0)
        self.assertEqual(self.open("/b", 1, pid=PID + 1), wire.ENOSPC)
        self.assertEqual(self.open("/missing/b", 1, pid=PID + 1), wire.ENOENT)

    def test_a_rename_onto_a_file_gives_its_name_and_bytes_back(self):
        self.few(NAMES_PER_OWNER=2, DATA_BYTES_MAX=4)
        a, b = self.open("/a", 1 | 16), self.open("/b", 1 | 16)
        self.assertEqual(self.ask(wire.WRITE, struct.pack("<I", b) + b"full")[0], 0)
        self.assertEqual(self.ask(wire.WRITE, struct.pack("<I", a) + b"x")[0], wire.ENOSPC)
        self.assertEqual(self.ask(wire.RENAME, named("/a", named("/b", b"\x01")))[0], 0)
        self.assertEqual(self.ask(wire.WRITE, struct.pack("<I", a) + b"x")[0], 0)
        self.assertGreater(self.open("/c", 1), 0)

    def test_one_process_and_all_together_hold_so_many_handles(self):
        self.few(PER_OWNER_OPEN=2, MAX_OPEN=3)
        self.put("/f", b"")
        first = self.open("/f", 0)
        self.assertGreater(self.open("/f", 0), 0)
        self.assertEqual(self.open("/f", 0), wire.ENOSPC)
        self.assertGreater(self.open("/f", 0, pid=PID + 1), 0)
        self.assertEqual(self.open("/f", 0, pid=PID + 2), wire.ENOSPC)
        self.assertEqual(self.ask(wire.CLOSE, struct.pack("<I", first))[0], 0)
        self.assertGreater(self.open("/f", 0, pid=PID + 2), 0)
        self.vfs.handles.end(PID + 1)
        self.assertGreater(self.open("/f", 0), 0)
        self.assertEqual(self.open("/f", 0), wire.ENOSPC)

    def test_the_files_clients_made_hold_so_many_bytes(self):
        self.few(DATA_BYTES_MAX=8)
        self.put("/seed", b"")
        seed, fd = self.open("/seed", 16), self.open("/f", 1 | 16)
        write = lambda fd, data: self.ask(wire.WRITE, struct.pack("<I", fd) + data)[0]
        self.assertEqual(write(seed, b"a file of the seed is not counted"), 0)
        self.assertEqual(write(fd, b"12345678"), 0)
        self.assertEqual(write(fd, b"9"), wire.ENOSPC)
        self.assertEqual(self.ask(wire.PWRITE, struct.pack("<IQ", fd, 8) + b"9")[0], wire.ENOSPC)
        self.assertEqual(self.ask(wire.PWRITE, struct.pack("<IQ", fd, 0) + b"ab")[0], 0)
        other = self.open("/g", 1 | 16)
        self.assertEqual(write(other, b"1"), wire.ENOSPC)
        self.assertEqual(self.ask(wire.TRUNCATE, named("/f", struct.pack("<Q", 9)))[0], wire.ENOSPC)
        self.assertEqual(self.ask(wire.TRUNCATE, named("/f", struct.pack("<Q", 2)))[0], 0)
        self.assertEqual(write(other, b"123456"), 0)
        self.assertEqual(self.ask(wire.PWRITE, struct.pack("<IQ", fd, 2) + b"3")[0], wire.ENOSPC)
        self.assertGreater(self.open("/g", 2 | 16), 0)
        self.assertEqual(self.ask(wire.PWRITE, struct.pack("<IQ", fd, 2) + b"345678")[0], 0)

    def test_the_report_names_the_most_held_against_each_bound(self):
        self.put("/seed", b"")
        self.vfs.budget.seed = 1
        fd = self.open("/f", 1 | 16)
        self.ask(wire.WRITE, struct.pack("<I", fd) + b"12345")
        self.ask(wire.UNLINK, named("/f"))
        self.assertEqual(self.vfs.budget.lines(), [
            "names 2 of 8192", "names of one process 1 of 2048", "bytes 5 of 167772160",
            "handles 1 of 1024", "handles of one process 1 of 512"])


if __name__ == "__main__":
    unittest.main()
