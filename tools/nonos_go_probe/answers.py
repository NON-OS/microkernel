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
"""The calls the probe answers itself, each as the kernel handler under
src/syscall/microkernel words its answer: the clocks, random bytes, the
arguments, the process table, standard output and input."""

import os
import struct
import time

from .host_calls import value

ENOENT, EINVAL, ENOSYS = 2, 22, 38
STDOUT_MAX, RANDOM_MAX = 256, 4096
HEADER, ENTRY, VERSION = 184, 136, 4


def time_ms(m, t, a):
    return value(int(time.time() * 1000))


def monotonic_ms(m, t, a):
    return value(int((time.monotonic() - m.started) * 1000) + 1)


def clock_page(m, t, a):
    """The probe maps no clock page; a program then asks MkTimeMonotonic."""
    return value(-ENOSYS)


def stdout_write(m, t, a):
    if a[0] == 0 or a[1] == 0 or a[1] > STDOUT_MAX:
        return value(-EINVAL)
    m.wrote(t.proc, t.proc.mem.read(a[0], a[1]))
    return value(a[1])


def stdin_read(m, t, a):
    if a[0] == 0 or a[1] == 0:
        return value(-EINVAL)
    p = t.proc
    if not p.stdin:
        return value(-ENOENT if p.stdin_closed else 0)
    data, p.stdin = bytes(p.stdin[:a[1]]), p.stdin[a[1]:]
    p.mem.write(a[0], data)
    return value(len(data))


def args(m, t, a):
    blob = t.proc.args
    if a[0] and a[1] >= len(blob):
        t.proc.mem.write(a[0], blob)
    return value(len(blob))


def random(m, t, a):
    if a[0] == 0 or a[1] == 0 or a[1] > RANDOM_MAX:
        return value(-EINVAL)
    t.proc.mem.write(a[0], os.urandom(a[1]))
    return value(a[1])


def proc_stat(m, t, a):
    live = [p for p in m.procs.values() if p.code is None]
    if a[0] == 0 or a[1] == 0:
        return value(len(live))
    live = live[:a[1]]
    head = bytearray(HEADER)
    struct.pack_into("<II", head, 8, len(live), VERSION)
    struct.pack_into("<I", head, 128, m.cpus)
    out = bytes(head)
    for p in live:
        entry = bytearray(ENTRY)
        name = p.name.encode()[:24]
        struct.pack_into("<IBB", entry, 0, p.pid, 2, len(name))
        struct.pack_into("<Q", entry, 16, p.caps)
        entry[40:40 + len(name)] = name
        struct.pack_into("<I", entry, 64, p.parent.pid if p.parent else 0)
        out += bytes(entry)
    t.proc.mem.write(a[0], out)
    return value(len(live))


CALLS = {"MTMS": time_ms, "MMON": monotonic_ms, "MCPG": clock_page, "MSOW": stdout_write,
         "MSRD": stdin_read, "MKAR": args, "CRND": random, "MPST": proc_stat}
