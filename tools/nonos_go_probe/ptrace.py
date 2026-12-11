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
"""ptrace as the probe uses it, on x86_64 Linux: a traced thread stops at
each system call instruction, twice, and the probe reads and writes its
registers and its memory."""

import ctypes
import os

TRACEME, CONT, KILL, GETREGS, SETREGS, SYSCALL = 0, 7, 8, 12, 13, 24
SETOPTIONS, GETEVENTMSG = 0x4200, 0x4201
O_SYSGOOD, O_CLONE, O_EXITKILL = 0x1, 0x8, 0x100000
EVENT_CLONE = 3
WALL = 0x40000000
MASK = (1 << 64) - 1

_libc = ctypes.CDLL(None, use_errno=True)
_libc.ptrace.restype = ctypes.c_long
_libc.ptrace.argtypes = [ctypes.c_long, ctypes.c_long, ctypes.c_void_p, ctypes.c_void_p]

_NAMES = ("r15 r14 r13 r12 rbp rbx r11 r10 r9 r8 rax rcx rdx rsi rdi orig_rax rip cs "
          "eflags rsp ss fs_base gs_base ds es fs gs").split()


class Regs(ctypes.Structure):
    _fields_ = [(n, ctypes.c_ulonglong) for n in _NAMES]

    def copy(self):
        out = Regs()
        ctypes.memmove(ctypes.byref(out), ctypes.byref(self), ctypes.sizeof(Regs))
        return out


def _call(request, tid, addr=0, data=0):
    ctypes.set_errno(0)
    r = _libc.ptrace(request, tid, addr, data)
    if r == -1 and ctypes.get_errno():
        raise OSError(ctypes.get_errno(), f"ptrace {request} on {tid}")
    return r


def traceme():
    _call(TRACEME, 0)


def usable():
    """Whether this host lets a process be traced: a sandbox may refuse."""
    pid = os.fork()
    if pid == 0:
        try:
            traceme()
        except OSError:
            os._exit(1)
        os._exit(0)
    return os.waitpid(pid, 0)[1] == 0


def options(tid):
    _call(SETOPTIONS, tid, 0, O_SYSGOOD | O_CLONE | O_EXITKILL)


def getregs(tid):
    regs = Regs()
    _call(GETREGS, tid, 0, ctypes.addressof(regs))
    return regs


def setregs(tid, regs):
    _call(SETREGS, tid, 0, ctypes.addressof(regs))


def resume(tid, signal=0):
    """Run tid to its next system call stop, delivering signal."""
    _call(SYSCALL, tid, 0, signal)


def eventmsg(tid):
    out = ctypes.c_ulong()
    _call(GETEVENTMSG, tid, 0, ctypes.addressof(out))
    return out.value


class Fault(Exception):
    """An address a traced process gave that it has nothing mapped at."""


class Memory:
    """The memory of a traced process, through /proc/PID/mem."""

    def __init__(self, pid):
        self.fd = os.open(f"/proc/{pid}/mem", os.O_RDWR)

    def read(self, addr, n):
        try:
            out = os.pread(self.fd, n, addr) if n else b""
        except (OSError, OverflowError):
            out = None
        if out is None or len(out) != n:
            raise Fault(f"{n} bytes at {addr:#x}")
        return out

    def write(self, addr, data):
        try:
            done = os.pwrite(self.fd, data, addr) if data else 0
        except (OSError, OverflowError):
            done = -1
        if done != len(data):
            raise Fault(f"{len(data)} bytes at {addr:#x}")

    def close(self):
        os.close(self.fd)
