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
"""The calls that reach a service: the lookup of its port, the call that
carries a request to it and brings the reply, and the question whether a
process holds a capability. The probe runs one service, the file service;
a lookup of any other is answered ENOENT and counted with the unanswered
calls: a program that reaches for it is not predicted by the run."""

import struct

from .host_calls import value

EPERM, ENOENT, ESRCH, EINVAL = 1, 2, 3, 22
NAME_MAX = 64
VFS_NAME, VFS_PORT, VFS_PID = "vfs_pool", 0x5646, 2
FILE_SYSTEM = 1 << 6


def service_lookup(m, t, a):
    if a[1] == 0 or a[1] > NAME_MAX:
        return value(-EINVAL)
    name = t.proc.mem.read(a[0], a[1]).decode(errors="replace")
    if name != VFS_NAME:
        m.miss("service-" + "".join(c if c.isalnum() or c in "._-" else "?" for c in name))
        return value(-ENOENT)
    if a[2]:
        t.proc.mem.write(a[2], struct.pack("<I", VFS_PORT))
    if a[3]:
        t.proc.mem.write(a[3], struct.pack("<I", VFS_PID))
    return value(0)


def ipc_call(m, t, a):
    port, req, req_len, rsp, rsp_cap = a[:5]
    if rsp_cap == 0:
        return value(-EINVAL)
    if port != VFS_PORT:
        return value(-ESRCH)
    may = bool(t.proc.caps & FILE_SYSTEM)
    out = m.vfs.call(t.tid, t.proc.pid, may, t.proc.mem.read(req, req_len), t.proc.root)
    if out is None:
        return value(-EINVAL)
    t.proc.mem.write(rsp, out[:rsp_cap])
    return value(min(len(out), rsp_cap))


def cap_check(m, t, a):
    """A process asks about itself; about another it is refused."""
    if m.process_of(a[0]) is not t.proc:
        return value(-EPERM)
    return value(1 if t.proc.caps & a[1] == a[1] else 0)


CALLS = {"MSVL": service_lookup, "MICL": ipc_call, "MCCK": cap_check}
