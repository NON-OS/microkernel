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
"""The calls a parent makes about a child it started: MkProcOutput drains
what the child wrote, MkProcInput feeds its standard input, MkWait reads
its exit code, MkPidAlive says whether it runs and MkKill ends it. Each
answers only the parent, as the kernel handlers do."""

import os
import signal
import time

from .host_calls import retry, value
from .spawn import spawn

EPERM, ENOENT, ECHILD, EINVAL, ETIMEDOUT = 1, 2, 10, 22, 110
WAIT_SLICE_MS = 5


def _child(m, t, pid):
    p = m.procs.get(pid)
    return p if p is not None and p.parent is t.proc else None


def output(m, t, a):
    child = _child(m, t, a[0])
    if a[1] == 0 or a[2] == 0:
        return value(-EINVAL)
    if child is None:
        return value(-EPERM)
    data, child.output = bytes(child.output[:a[2]]), child.output[a[2]:]
    t.proc.mem.write(a[1], data)
    return value(len(data))


def feed(m, t, a):
    child = _child(m, t, a[0])
    if a[1] == 0 and a[2] != 0:
        return value(-EINVAL)
    if child is None:
        return value(-EPERM)
    if child.code is not None:
        return value(-ENOENT)
    if a[2] == 0:
        child.stdin_closed = True
    else:
        child.stdin += t.proc.mem.read(a[1], a[2])
        child.stdin_closed = False
    return value(a[2])


def wait(m, t, a):
    child = _child(m, t, a[0])
    if child is None or child.reaped:
        return value(-ECHILD)
    if child.code is not None:
        child.reaped, t.wait_until = True, None
        return value(child.code)
    now = time.monotonic()
    if t.wait_until is None:
        t.wait_until = now + a[1] / 1000
    if now >= t.wait_until:
        t.wait_until = None
        return value(-ETIMEDOUT)
    return retry(WAIT_SLICE_MS)


def alive(m, t, a):
    p = m.process_of(a[0])
    return value(1 if p is not None and p.code is None else 0)


def kill(m, t, a):
    if a[1] not in (signal.SIGINT, signal.SIGTERM, signal.SIGKILL):
        return value(-EINVAL)
    child = _child(m, t, a[0])
    if child is None:
        return value(-EPERM)
    if child.code is None:
        child.code = 128 + a[1]
        os.kill(child.pid, signal.SIGKILL)
    return value(0)


CALLS = {"MSPN": spawn, "MOUT": output, "MPIN": feed, "MWAT": wait, "MPAL": alive, "MKIL": kill}
