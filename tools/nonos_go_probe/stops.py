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
"""What the probe does at each stop of a traced thread: at the entry of a call
the call is decided and, when this host is to make it, put in the terms
of the host; at its exit the answer goes in the result register and every
other register is as the call found it. A new thread is put at its entry
on its own stack, and a thread that is gone takes its process with it
when it was the first."""

import os

from . import host_calls, program, ptrace

EFAULT = 14


def enter(m, t):
    regs = ptrace.getregs(t.tid)
    t.regs = regs.copy()
    try:
        act = m.decide(t, regs.orig_rax, (regs.rdi, regs.rsi, regs.rdx, regs.r10, regs.r8, regs.r9))
    except ptrace.Fault:
        act = host_calls.value(-EFAULT)
    t.pending = act
    if act[0] == "retry":
        act = host_calls.linux(host_calls.POLL, 0, 0, act[1])
    if act[0] == "linux":
        regs.orig_rax = act[1]
        regs.rdi, regs.rsi, regs.rdx, regs.r10, regs.r8, regs.r9 = act[2]
    else:
        regs.orig_rax = ptrace.MASK
    ptrace.setregs(t.tid, regs)


def leave(m, t):
    act, t.pending = t.pending, None
    got, out = ptrace.getregs(t.tid).rax, t.regs
    if act[0] == "retry":
        # Back onto the call instruction, to be asked again.
        out.rip, out.rax = out.rip - 2, out.orig_rax
    elif act[0] == "linux":
        signed = got - (1 << 64) if got >> 63 else got
        out.rax = (act[3](signed) if act[3] else signed) & ptrace.MASK
    else:
        out.rax = act[1] & ptrace.MASK
    out.orig_rax = ptrace.MASK
    ptrace.setregs(t.tid, out)


def begin(m, t):
    """The first stop of a new thread: put it at its entry, on its stack."""
    regs = ptrace.getregs(t.tid)
    (regs.rip, regs.rsp), regs.orig_rax, t.start = t.start, ptrace.MASK, None
    ptrace.setregs(t.tid, regs)
    ptrace.resume(t.tid)


def cloned(m, parent, tid):
    t = m.threads[tid] = program.Thread(tid, parent.proc)
    t.start = parent.clone_start
    if tid in m.early:
        m.early.discard(tid)
        begin(m, t)


def gone(m, tid, status):
    t = m.threads.pop(tid, None)
    if t is None or tid != t.proc.pid:
        return
    p = t.proc
    if p.code is None:
        p.code = os.WEXITSTATUS(status) if os.WIFEXITED(status) else 128 + os.WTERMSIG(status)
    p.stdin_closed = True
    m.vfs.handles.end(p.pid)
    p.mem.close()
