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
"""The loop of the probe: start the first program, then take each stop of each
traced thread in turn until that program has ended. NONOS delivers no
signal to a native program, so a signal this host raises in one is a
fault: it is noted and the program ended."""

import os
import signal

from . import program, ptrace, spawn, stops

SYSCALL_STOP = signal.SIGTRAP | 0x80


def fault(m, t, sig):
    regs = ptrace.getregs(t.tid)
    m.note(f"{t.proc.name}: fault, signal {sig} at {regs.rip:#x}")
    if t.proc.code is None:
        t.proc.code = 128 + sig
    os.kill(t.proc.pid, signal.SIGKILL)


def stop(m, tid, status):
    t, sig, event = m.threads.get(tid), os.WSTOPSIG(status), status >> 16
    if t is None:
        # A new thread stopped before the event that names it.
        m.early.add(tid)
    elif sig == SYSCALL_STOP:
        (stops.enter if t.pending is None else stops.leave)(m, t)
        ptrace.resume(tid)
    elif sig == signal.SIGTRAP and event == ptrace.EVENT_CLONE:
        stops.cloned(m, t, ptrace.eventmsg(tid))
        ptrace.resume(tid)
    elif sig == signal.SIGSTOP and t.start is not None:
        stops.begin(m, t)
    elif sig == signal.SIGTRAP:
        ptrace.resume(tid)
    else:
        fault(m, t, sig)


def step(m):
    tid, status = os.waitpid(-1, ptrace.WALL)
    if os.WIFEXITED(status) or os.WIFSIGNALED(status):
        stops.gone(m, tid, status)
        return
    try:
        stop(m, tid, status)
    except ProcessLookupError:
        # The process of the thread ended under its stop; its exit is told next.
        return


def run(m, path, name, cwd, env, argv):
    """Runs the image at path as the first program; its exit code."""
    block = program.start_block(cwd, env, [name] + list(argv))
    size = os.path.getsize(path)
    if size > spawn.ELF_MAX:
        # The probe starts its first program whatever its size, and says so.
        m.note(f"{name}: an image of {size} bytes is over the kernel bound of {spawn.ELF_MAX}")
    first, thread = program.launch(path, name, block, m.caps, None)
    first.root = m.file_root
    m.adopt(first, thread)
    try:
        while first.pid in m.threads:
            step(m)
    finally:
        for p in m.procs.values():
            if p.pid in m.threads:
                os.kill(p.pid, signal.SIGKILL)
    return first.code
