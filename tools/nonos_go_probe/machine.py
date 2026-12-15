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
"""The machine the probe is to a program: every thread of every program
it started stops here at each system call instruction, and the call is
answered from the kernel table (abi.py) by this host (host_calls.py) or
by the probe (answers.py, services.py, children.py, spawn.py). A call the
table does not hold, or the probe has no answer for, is answered ENOSYS
and counted as unanswered, as is a file operation or a service the probe
does not have; a call the capabilities of the program do not cover
ends the program, as the kernel ends a capsule outside its manifest."""

import time

from . import abi, answers, children, host_calls, ptrace, roots, services
from .vfs import Vfs

ENOSYS = 38


class Machine:
    def __init__(self, root, work, caps, cpus=2, lift=False, out=None):
        self.work, self.caps, self.cpus, self.lift, self.out = work, caps, cpus, lift, out
        # The file root of the first program and the images of a tool pack.
        self.file_root, self.pack = None, {}
        self.table = abi.Table()
        self.notes, self.census, self.unanswered = [], {}, {}
        self.vfs = Vfs(root, self.note, self.miss)
        self.procs, self.threads, self.early = {}, {}, set()
        self.started = time.monotonic()
        named = {**host_calls.CALLS, **answers.CALLS, **services.CALLS, **children.CALLS,
                 **roots.CALLS}
        self.handlers = {abi.number(k): v for k, v in named.items()}

    def note(self, text):
        if text not in self.notes:
            self.notes.append(text)

    def miss(self, name):
        """One more call, file operation or service the probe has no
        answer for."""
        self.unanswered[name] = self.unanswered.get(name, 0) + 1

    def adopt(self, proc, thread):
        self.procs[proc.pid], self.threads[thread.tid] = proc, thread
        ptrace.resume(thread.tid)

    def process_of(self, pid):
        t = self.threads.get(pid)
        return t.proc if t else self.procs.get(pid)

    def wrote(self, proc, data):
        """The output of a program: its parent drains it, and the probe
        prints that of the first program."""
        if proc.parent is not None:
            proc.output += data
        elif self.out is not None:
            self.out.write(data)
            self.out.flush()

    def decide(self, t, nr, a):
        name = abi.tag(nr)
        self.census[name] = self.census.get(name, 0) + 1
        handler = self.handlers.get(nr)
        if not self.table.known(nr) or handler is None:
            self.miss(name)
            return host_calls.value(-ENOSYS)
        missing = self.table.missing(nr, t.proc.caps)
        if missing:
            self.note(f"{t.proc.name}: {name} needs {', '.join(missing)}: ended, outside its capabilities")
            return host_calls.exit_group(self, t, (255,))
        return handler(self, t, a)
