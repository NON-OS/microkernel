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
"""The file root of a process: what MkFileRoot answers it, and that the
file service of the probe holds a rooted process to its root."""

import struct
import unittest

from nonos_go_probe import fakes, roots, services, wire
from nonos_go_probe.storecase import PID, Store, frame, named
from nonos_go_probe.test_calls import ask

RUN = "/tmp/go/1.1"


class FileRoot(unittest.TestCase):
    def test_a_process_reads_its_own_root_alone(self):
        p = fakes.process(5, root=RUN)
        t, other = fakes.thread(p), fakes.process(6)
        m = fakes.machine(p, other)
        self.assertEqual(ask(roots.file_root, m, t, 5, 0x100, 4096), len(RUN))
        self.assertEqual(p.mem.at[0x100], RUN.encode())
        self.assertEqual(ask(roots.file_root, m, t, 5, 0x100, len(RUN) - 1), -34)
        self.assertEqual(ask(roots.file_root, m, t, 6, 0x100, 4096), -1)
        p.root = None
        self.assertEqual(ask(roots.file_root, m, t, 5, 0x100, 4096), 0)

    def test_the_service_is_told_the_root_of_the_caller(self):
        p = fakes.process(5, caps=0x48, root=RUN)
        asked = []
        vfs = fakes.SimpleNamespace(call=lambda tid, pid, may, req, root: asked.append(root) or b"x")
        p.mem.write(0x100, b"request")
        ask(services.ipc_call, fakes.machine(p, vfs=vfs), fakes.thread(p), services.VFS_PORT,
            0x100, 7, 0x300, 4)
        self.assertEqual(asked, [RUN])


class Held(Store):
    def status(self, op, body, root):
        out = self.vfs.call(PID, PID, True, frame(op, body), root)
        return struct.unpack_from("<i", out, 20)[0]

    def test_a_rooted_process_reaches_its_root_and_nothing_beside_it(self):
        self.put(RUN + "/child/build/cache/a", b"")
        self.put(RUN + "/child/run.0/hello.elf", b"")
        self.put(RUN + "/child/build2/x", b"")
        build, run0 = RUN + "/child/build", RUN + "/child/run.0"
        self.assertEqual(self.status(wire.STAT, named(build + "/cache/a"), build), 0)
        self.assertEqual(self.status(wire.STAT, named(build), build), 0)
        self.assertEqual(self.status(wire.STAT, named(build + "/cache/a"), run0), wire.ENOENT)
        self.assertEqual(self.status(wire.STAT, named(RUN + "/child/build2/x"), build), wire.ENOENT)
        self.assertEqual(self.status(wire.STAT, named("/"), build), wire.ENOENT)
        self.assertEqual(self.status(wire.STAT, named(build + "/cache/a"), None), 0)

    def test_a_rename_out_of_the_root_is_refused(self):
        self.put(RUN + "/child/build/a", b"")
        src = named(RUN + "/child/build/a", named(RUN + "/out"))
        self.assertEqual(self.status(wire.RENAME, src, RUN + "/child/build"), wire.ENOENT)


if __name__ == "__main__":
    unittest.main()
