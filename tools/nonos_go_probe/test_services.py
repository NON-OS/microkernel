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

"""The calls that reach a service: the lookup, the call that carries a
request to the file service, and the question about a capability."""

import struct
import unittest

from nonos_go_probe import fakes, services
from nonos_go_probe.test_calls import ask

IPC, FILE_SYSTEM = 0x8, 0x40


class Services(unittest.TestCase):
    def setUp(self):
        self.p = fakes.process(5, caps=IPC | FILE_SYSTEM)
        self.t = fakes.thread(self.p)
        self.asked = []
        vfs = fakes.SimpleNamespace(call=lambda tid, pid, may, req, root: self.asked.append((pid, may, req)) or b"reply!")
        self.m = fakes.machine(self.p, vfs=vfs)

    def test_the_file_service_is_found_and_any_other_is_counted_unanswered(self):
        self.p.mem.write(0x100, b"vfs_pool")
        self.assertEqual(ask(services.service_lookup, self.m, self.t, 0x100, 8, 0x200, 0x208), 0)
        self.assertEqual(self.p.mem.at[0x200], struct.pack("<I", services.VFS_PORT))
        self.p.mem.write(0x100, b"net.dns")
        self.assertEqual(ask(services.service_lookup, self.m, self.t, 0x100, 7, 0x200, 0), -2)
        self.assertEqual(self.m.missed, ["service-net.dns"])
        self.assertEqual(ask(services.service_lookup, self.m, self.t, 0x100, 65, 0, 0), -22)

    def test_a_call_carries_the_request_and_cuts_the_reply_to_its_room(self):
        self.p.mem.write(0x100, b"request")
        port = services.VFS_PORT
        self.assertEqual(ask(services.ipc_call, self.m, self.t, port, 0x100, 7, 0x300, 4), 4)
        self.assertEqual((self.asked, self.p.mem.at[0x300]), ([(5, True, b"request")], b"repl"))
        self.assertEqual(ask(services.ipc_call, self.m, self.t, port + 1, 0x100, 7, 0x300, 4), -3)
        self.assertEqual(ask(services.ipc_call, self.m, self.t, port, 0x100, 7, 0x300, 0), -22)

    def test_a_process_without_file_access_is_told_so_by_the_service(self):
        self.p.caps = IPC
        self.p.mem.write(0x100, b"request")
        ask(services.ipc_call, self.m, self.t, services.VFS_PORT, 0x100, 7, 0x300, 16)
        self.assertEqual(self.asked, [(5, False, b"request")])

    def test_a_process_asks_about_its_own_capabilities_alone(self):
        other = fakes.process(6)
        self.m.procs[6] = other
        self.assertEqual(ask(services.cap_check, self.m, self.t, 5, FILE_SYSTEM), 1)
        self.assertEqual(ask(services.cap_check, self.m, self.t, 5, 1 << 44), 0)
        self.assertEqual(ask(services.cap_check, self.m, self.t, 6, FILE_SYSTEM), -1)


if __name__ == "__main__":
    unittest.main()
