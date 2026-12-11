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

"""Where a Go build traps into the kernel. The Go compiler emits no trap
instruction of its own, so every one in a Go program was written in an
assembly file of the build. The port has two such files per machine, the Mk
calls of the runtime and those of the syscall package; a trap in any other file of
the build is a call the port does not account for. A trap is read by its
name and from the bytes an assembly file spells as data in its code. On
arm64, where every instruction is one aligned word, the image itself is
read too; no amd64 image is, since its instructions have no alignment to
read them by."""

import re
import struct

from . import image

OWN = ("runtime/sys_nonos_{arch}.s", "syscall/asm_nonos_{arch}.s")
# SYSCALL, SYSENTER and INT 0x80 on amd64, SVC on arm64, by name.
NAMED = re.compile(r"\b(SYSCALL|SYSENTER|SVC)\b|\bINT\s+\$(0x80|128)\b", re.I)
SPELLED = re.compile(r"\s*(BYTE|WORD|LONG|DWORD|QUAD)\s+\$(0x[0-9a-f]+|\d+)\s*$", re.I)
# How many bytes a data word of the assembler is, per machine.
WIDTH = {"amd64": {"BYTE": 1, "WORD": 2, "LONG": 4, "QUAD": 8},
         "arm64": {"BYTE": 1, "WORD": 4, "LONG": 4, "DWORD": 8}}
AMD64_TRAPS = (b"\x0f\x05", b"\x0f\x34", b"\xcd\x80")
# SVC with any immediate: the 16 bits from bit 5 are the immediate.
SVC_MASK, SVC = 0xFFE0001F, 0xD4000001
PF_X = 1


def svc_in(code, first=0):
    """How many SVC words code holds at instruction alignment."""
    return sum(1 for at in range(first, len(code) - 3, 4)
               if struct.unpack_from("<I", code, at)[0] & SVC_MASK == SVC)


def spelled(run, arch):
    """How many traps the bytes of one run of data words hold."""
    return svc_in(run) if arch == "arm64" else sum(run.count(t) for t in AMD64_TRAPS)


def count(text, arch="amd64"):
    """How many trap instructions an assembly source holds, comments apart."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    n, run = 0, b""
    for line in text.splitlines():
        for part in line.split("//")[0].split(";"):
            word = SPELLED.match(part)
            if word and word.group(1).upper() in WIDTH[arch]:
                size = WIDTH[arch][word.group(1).upper()]
                run += (int(word.group(2), 0) & ((1 << 8 * size) - 1)).to_bytes(size, "little")
            elif part.strip():
                n += spelled(run, arch) + len(NAMED.findall(part))
                run = b""
    return n + spelled(run, arch)


def holders(files, arch="amd64"):
    """{path: traps} of each assembly file that holds one."""
    out = {}
    for path in files:
        with open(path, encoding="utf-8", errors="replace") as f:
            n = count(f.read(), arch)
        if n:
            out[path] = n
    return out


def own(src, arch):
    """The trap files of the port under the Go source directory src."""
    return {f"{src.rstrip('/')}/{name.format(arch=arch)}" for name in OWN}


def verdict(src, arch, files):
    """(traps, files, faults) of a build: the traps its files of the port
    hold, how many of those files it has, and why it is refused."""
    held, mine = holders(files, arch), own(src, arch)
    faults = [f"{path}: traps into the kernel and is no file of the port"
              for path in sorted(set(held) - mine)]
    faults += [f"{path}: a trap file of the port is not in the build" for path in sorted(mine - set(held))]
    return sum(held[path] for path in mine & set(held)), len(mine & set(held)), faults


def svc_words(img):
    """How many SVC words the executable segments of an arm64 image hold,
    at instruction alignment."""
    return sum(svc_in(img.data[off:off + filesz], -va % 4)
               for _, flags, off, va, _, filesz, _, _ in img.of_type(image.PT_LOAD) if flags & PF_X)
