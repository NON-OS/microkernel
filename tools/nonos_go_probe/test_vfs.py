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
"""The file service of the probe, asked as the Go port asks it: frames in,
frames out, over a directory that stands for the store."""

import struct
import unittest

from nonos_go_probe import wire
from nonos_go_probe.storecase import PID, Store, frame, named


class Frames(Store):
    def test_a_caller_without_file_system_is_refused(self):
        self.assertEqual(self.ask(wire.STAT, named("/"), may=False)[0], wire.EACCES)

    def test_a_payload_naming_another_pid_is_refused(self):
        out = self.vfs.call(PID, PID, True, frame(wire.STAT, named("/"), pid=PID + 1))
        self.assertEqual(struct.unpack_from("<i", out, 20)[0], wire.EACCES)

    def test_a_frame_that_does_not_decode_gets_no_reply(self):
        self.assertIsNone(self.vfs.call(PID, PID, True, b"short"))

    def test_an_operation_with_no_answer_is_refused_and_counted_unanswered(self):
        self.assertEqual(self.ask(12, named("/a"))[0], wire.EINVAL)
        self.assertEqual(self.missed, ["file-operation-12"])
        self.assertEqual(self.ask(wire.STAT, named("/"))[0], 0)
        self.assertEqual(self.missed, ["file-operation-12"])

    def test_a_path_is_as_long_as_its_length_byte_says(self):
        self.put("/" + "p" * 254, b"")
        self.assertEqual(self.ask(wire.STAT, named("/" + "p" * 254))[0], 0)
        self.assertEqual(self.ask(wire.STAT, bytes([200]) + b"/short")[0], wire.EINVAL)
        self.assertEqual(self.ask(wire.STAT, b"\0")[0], wire.EINVAL)

    def test_a_path_that_climbs_is_refused(self):
        self.assertEqual(self.ask(wire.STAT, named("/a/../b"))[0], wire.EINVAL)
        self.assertEqual(self.ask(wire.STAT, named("a"))[0], wire.EINVAL)


class Files(Store):
    def test_a_file_is_made_written_read_back_and_stat_says_its_size(self):
        fd = self.open("/f", 1 | 16)
        self.assertEqual(self.ask(wire.WRITE, struct.pack("<I", fd) + b"hello")[1], struct.pack("<I", 5))
        self.assertEqual(self.ask(wire.SEEK, struct.pack("<IBq", fd, 0, 1))[1], struct.pack("<Q", 1))
        self.assertEqual(self.ask(wire.READ, struct.pack("<II", fd, 3))[1], b"ell")
        self.assertEqual(self.ask(wire.PREAD, struct.pack("<IIQ", fd, 9, 3))[1], b"lo")
        self.assertEqual(self.ask(wire.PWRITE, struct.pack("<IQ", fd, 5) + b"!")[0], 0)
        self.assertEqual(self.ask(wire.CLOSE, struct.pack("<I", fd))[0], 0)
        size, flags = struct.unpack_from("<QI", self.ask(wire.STAT, named("/f"))[1])
        self.assertEqual((size, flags), (6, 2))

    def test_a_handle_is_its_owner_alone_and_ends_with_it(self):
        fd = self.open("/f", 1)
        self.assertEqual(self.ask(wire.READ, struct.pack("<II", fd, 1), pid=PID + 1)[0], wire.EBADF)
        self.vfs.handles.end(PID)
        self.assertEqual(self.ask(wire.READ, struct.pack("<II", fd, 1))[0], wire.EBADF)

    def test_an_exclusive_create_of_a_taken_name_is_refused(self):
        self.put("/f", b"x")
        self.assertEqual(self.open("/f", 1 | 8), wire.EEXIST)
        self.assertEqual(self.open("/f", 8), wire.EINVAL)
        self.assertEqual(self.open("/missing", 0), wire.ENOENT)

    def test_capsules_is_read_only(self):
        self.put("/capsules/p.elf", b"x")
        self.assertEqual(self.open("/capsules/p.elf", 16), wire.EACCES)
        self.assertGreater(self.open("/capsules/p.elf", 0), 0)
        self.assertEqual(self.ask(wire.UNLINK, named("/capsules/p.elf"))[0], wire.EACCES)

    def test_a_lock_another_handle_holds_answers_eagain(self):
        self.put("/f", b"x")
        a, b = self.open("/f", 0), self.open("/f", 0, pid=PID + 1)
        lock = lambda fd, mode, pid: self.ask(wire.LOCK, struct.pack("<IB", fd, mode), pid)[0]
        self.assertEqual(lock(a, 1, PID), 0)
        self.assertEqual(lock(b, 1, PID + 1), 0)
        self.assertEqual(lock(b, 2, PID + 1), wire.EAGAIN)
        self.assertEqual(lock(a, 0, PID), 0)
        self.assertEqual(lock(b, 2, PID + 1), 0)
        self.assertEqual(lock(a, 1, PID), wire.EAGAIN)
        self.vfs.handles.end(PID + 1)
        self.assertEqual(lock(a, 2, PID), 0)

    def test_a_lock_is_against_the_handles_of_its_own_file(self):
        self.put("/f", b"x")
        self.put("/g", b"x")
        f, g = self.open("/f", 0), self.open("/g", 0, pid=PID + 1)
        lock = lambda fd, mode, pid: self.ask(wire.LOCK, struct.pack("<IB", fd, mode), pid)[0]
        self.assertEqual(lock(f, 2, PID), 0)
        self.assertEqual(lock(g, 2, PID + 1), 0)
        self.assertEqual(lock(g, 3, PID + 1), wire.EINVAL)


if __name__ == "__main__":
    unittest.main()
