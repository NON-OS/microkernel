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
"""A program the probe runs: a traced process of this host, started from a
NONOS image with the arguments its parent gave it, its output and input
queues, the capabilities it holds, and its exit code once it has ended."""

import os

from . import image, ptrace

START = "\x01nonos-start/1"
AT_ENTRY = 9


class Thread:
    def __init__(self, tid, proc):
        self.tid, self.proc = tid, proc
        self.regs = self.pending = self.start = self.clone_start = self.wait_until = None


class Process:
    def __init__(self, pid, name, args, caps, parent):
        self.pid, self.name, self.args, self.caps, self.parent = pid, name, args, caps, parent
        self.mem = ptrace.Memory(pid)
        self.code = None
        self.output, self.stdin, self.stdin_closed = bytearray(), bytearray(), False
        self.reaped = False
        self.root = None  # the file root, None for the whole store


def start_block(cwd, env, argv):
    """The argument block of a started program: the start header with its
    working directory and environment, then its arguments."""
    words = [START, "cwd=" + cwd] + ["env=" + kv for kv in env] + ["\x01"] + list(argv)
    return "\0".join(words).encode()


def _entry(pid):
    with open(f"/proc/{pid}/auxv", "rb") as f:
        aux = f.read()
    for at in range(0, len(aux), 16):
        if int.from_bytes(aux[at:at + 8], "little") == AT_ENTRY:
            return int.from_bytes(aux[at + 8:at + 16], "little")
    raise image.Refused("the host gave the image no entry")


def launch(path, name, args, caps, parent):
    """Starts the image at path as a traced process stopped before its
    first instruction, its relocations applied; the Process and its first
    Thread."""
    with open(path, "rb") as f:
        img = image.Image(f.read())
    faults = img.faults()
    if faults:
        raise image.Refused(f"{name}: " + "; ".join(faults))
    pid = os.fork()
    if pid == 0:
        try:
            ptrace.traceme()
            os.execv(path, [name])
        finally:
            os._exit(127)
    _, status = os.waitpid(pid, ptrace.WALL)
    if not os.WIFSTOPPED(status):
        raise image.Refused(f"{name}: the host did not start it")
    ptrace.options(pid)
    proc = Process(pid, name, args, caps, parent)
    image.relocate(img, proc.mem, _entry(pid) - img.entry)
    return proc, Thread(pid, proc)
