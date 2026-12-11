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
"""The calls the probe hands to this host: memory, futexes, threads and
the exits are system calls of the host kernel itself, with
the arguments put as it takes them, and the answer put back as the NONOS
kernel words it. What an answer is: ("linux", number, arguments, post),
("value", answer) or ("retry", milliseconds)."""

import struct

EINVAL, ENOMEM, EEXIST = 22, 12, 17
MAX_MMAP = 256 << 20
POLL, MMAP, MUNMAP, YIELD, CLONE, EXIT, GETTID, FUTEX, EXIT_GROUP = 7, 9, 11, 24, 56, 60, 186, 202, 231
# One thread of the calling process: its memory, files and handlers shared.
THREAD = 0x100 | 0x200 | 0x400 | 0x800 | 0x10000 | 0x40000
PRIVATE_ANON, FIXED_NOREPLACE = 0x22, 0x100000
# A futex wait with no deadline is woken at least this often, and one with
# a deadline after at most a minute (src/syscall/microkernel/futex).
IDLE_WAKE_MS, LONGEST_WAIT_MS = 20, 60000


def linux(nr, *args, post=None):
    return ("linux", nr, args + (0,) * (6 - len(args)), post)


def value(v):
    return ("value", v)


def retry(ms):
    return ("retry", ms)


def mmap(m, t, a):
    addr, length, prot = a[0], a[1], a[2]
    if length == 0 or length > MAX_MMAP or addr & 0xFFF:
        return value(-EINVAL)
    flags = PRIVATE_ANON | (FIXED_NOREPLACE if addr else 0)
    # A fixed mapping over a page already present is refused, EINVAL.
    return linux(MMAP, addr, length, 1 | (prot & 6), flags, (1 << 64) - 1, 0,
                 post=lambda r: -EINVAL if r == -EEXIST else r)


def munmap(m, t, a):
    return linux(MUNMAP, a[0], a[1], post=lambda r: 0 if r == 0 else -EINVAL)


def futex_wait(m, t, a):
    ms = min(a[2] or IDLE_WAKE_MS, LONGEST_WAIT_MS)
    # The host wants its deadline in memory: the 16 bytes under the stack
    # pointer, which no NONOS program keeps anything in.
    at = t.regs.rsp - 16
    t.proc.mem.write(at, struct.pack("<qq", ms // 1000, ms % 1000 * 1_000_000))
    return linux(FUTEX, a[0], 0, a[1] & 0xFFFFFFFF, at, post=lambda r: 0)


def futex_wake(m, t, a):
    return linux(FUTEX, a[0], 1, a[1] & 0x7FFFFFFF, post=lambda r: max(r, 0))


def yield_(m, t, a):
    return linux(YIELD)


def set_tls(m, t, a):
    """The thread pointer is a register of the traced thread: it is set
    where the exit of the call writes the registers back."""
    t.regs.fs_base = a[0]
    return value(0)


def getpid(m, t, a):
    return linux(GETTID)


def thread_spawn(m, t, a):
    """The new thread starts at a[0] with its stack pointer a[1]; the loop
    puts it there at its first stop."""
    t.clone_start = (a[0], a[1])
    return linux(CLONE, THREAD, a[1], post=lambda r: r if r > 0 else -ENOMEM)


def _code(word):
    word &= 0xFFFFFFFF
    return word - (1 << 32) if word >> 31 else word


def exit_(m, t, a):
    """MkExit ends the calling thread; the first thread takes the rest of
    its process with it, and its code is the code of the process."""
    if t.tid != t.proc.pid:
        return linux(EXIT, 0)
    return exit_group(m, t, a)


def exit_group(m, t, a):
    if t.proc.code is None:
        t.proc.code = _code(a[0])
    return linux(EXIT_GROUP, a[0] & 0xFF)


CALLS = {"MMAP": mmap, "MUMP": munmap, "MFTW": futex_wait, "MFTK": futex_wake, "MYLD": yield_,
         "MSTB": set_tls, "MGPD": getpid, "MTSP": thread_spawn, "MEXT": exit_, "MEXG": exit_group}
