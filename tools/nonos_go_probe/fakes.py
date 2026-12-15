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

"""Stand-ins for the tests of the call handlers of the probe: memory that is a
table of the blocks a test placed, a process and its thread that no host
process backs, and a machine that only keeps what the handlers tell it."""

import time
from types import SimpleNamespace


class Memory:
    def __init__(self):
        self.at = {}

    def read(self, addr, n):
        return self.at[addr][:n]

    def write(self, addr, data):
        self.at[addr] = bytes(data)


def process(pid, caps=0, parent=None, name="prog", args=b"", root=None):
    return SimpleNamespace(pid=pid, name=name, args=args, caps=caps, parent=parent, mem=Memory(),
                           code=None, output=bytearray(), stdin=bytearray(), stdin_closed=False,
                           reaped=False, root=root)


def thread(proc):
    return SimpleNamespace(tid=proc.pid, proc=proc, wait_until=None)


def machine(*procs, lift=False, work=None, vfs=None, pack=None):
    m = SimpleNamespace(procs={p.pid: p for p in procs}, notes=[], written=[], lift=lift,
                        work=work, vfs=vfs, cpus=2, started=time.monotonic(), pack=pack or {})
    m.note = m.notes.append
    m.missed = []
    m.miss = m.missed.append
    m.wrote = lambda proc, data: m.written.append((proc.pid, data))
    m.process_of = m.procs.get
    m.adopt = lambda proc, thread: m.procs.__setitem__(proc.pid, proc)
    return m
