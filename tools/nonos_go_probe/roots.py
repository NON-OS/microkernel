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
"""MkFileRoot as the kernel answers it (src/syscall/microkernel/process/
file_root.rs): the one tree a process may reach in the store, 0 for the
whole store. A process asks about itself alone here; the file service of
the probe holds a rooted process to its root (vfs.py)."""

from .host_calls import value

EPERM, ERANGE = 1, 34


def file_root(m, t, a):
    if m.process_of(a[0]) is not t.proc:
        return value(-EPERM)
    root = t.proc.root
    if root is None:
        return value(0)
    data = root.encode()
    if len(data) > a[2]:
        return value(-ERANGE)
    t.proc.mem.write(a[1], data)
    return value(len(data))


CALLS = {"MFRT": file_root}
