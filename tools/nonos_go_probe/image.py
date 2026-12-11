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
"""A NONOS program image as the probe loads it: a static PIE for x86_64
with no interpreter, whose relative relocations the kernel applies before
the first instruction. The probe applies them in the traced process, since
the host kernel leaves that to the program."""

import struct

PT_LOAD, PT_DYNAMIC, PT_INTERP = 1, 2, 3
DT_NEEDED, DT_RELA, DT_RELASZ = 1, 7, 8
# The tables the kernel loader does not apply, each with the tag of its
# size: DT_JMPREL, DT_REL and DT_RELR.
UNAPPLIED = {23: 2, 17: 18, 36: 35}
EM_X86_64, EM_AARCH64 = 62, 183
# R_X86_64_RELATIVE and R_AARCH64_RELATIVE.
RELATIVE = {EM_X86_64: 8, EM_AARCH64: 1027}
ET_DYN = 3


class Refused(Exception):
    """An image the probe does not start, and why."""


class Image:
    def __init__(self, data):
        if data[:6] != b"\x7fELF\x02\x01":
            raise Refused("not a little-endian ELF64 image")
        self.data = data
        self.type, self.machine = self.words("<HH", 16)
        self.entry, phoff = self.words("<QQ", 24)
        phentsize, phnum = self.words("<HH", 54)
        self.segments = [self.words("<IIQQQQQQ", phoff + i * phentsize) for i in range(phnum)]

    def words(self, layout, at):
        """The words at file offset at; an image that ends before them is
        refused, as one cut short is."""
        try:
            return struct.unpack_from(layout, self.data, at)
        except struct.error:
            raise Refused(f"cut short: nothing at offset {at:#x}") from None

    def of_type(self, kind):
        return [s for s in self.segments if s[0] == kind]

    def offset(self, vaddr):
        """The file offset that holds vaddr."""
        for _, _, off, va, _, filesz, _, _ in self.of_type(PT_LOAD):
            if va <= vaddr < va + filesz:
                return off + vaddr - va
        raise Refused(f"address {vaddr:#x} is in no loaded segment")

    def dynamic(self):
        """The (tag, value) entries of the dynamic section."""
        out = []
        for _, _, off, _, _, filesz, _, _ in self.of_type(PT_DYNAMIC):
            for at in range(off, off + filesz, 16):
                entry = self.words("<QQ", at)
                if entry[0] == 0:
                    break
                out.append(entry)
        return out

    def relocations(self):
        """(offset, addend) of every relative relocation; any other kind
        is refused, as the kernel loader refuses it, and so is a table
        that loader does not apply."""
        dyn = dict(self.dynamic())
        for table, size in UNAPPLIED.items():
            if table in dyn and dyn.get(size, 1):
                raise Refused(f"a relocation table the kernel loader does not apply (tag {table})")
        if DT_RELA not in dyn:
            return []
        at, out = self.offset(dyn[DT_RELA]), []
        for i in range(dyn.get(DT_RELASZ, 0) // 24):
            off, info, addend = self.words("<QQq", at + i * 24)
            if info & 0xFFFFFFFF != RELATIVE.get(self.machine):
                raise Refused(f"relocation {i} is of kind {info & 0xFFFFFFFF}, not relative")
            out.append((off, addend))
        return out

    def faults(self, machine=EM_X86_64):
        """Why this is not a NONOS static PIE for machine; empty when it is."""
        out = []
        if self.type != ET_DYN:
            out.append("not position independent (ET_DYN)")
        if self.machine != machine:
            out.append(f"machine {self.machine}, not {machine}")
        if self.of_type(PT_INTERP):
            out.append("names an interpreter")
        if any(t == DT_NEEDED for t, _ in self.dynamic()):
            out.append("needs a shared library")
        try:
            self.relocations()
        except Refused as why:
            out.append(str(why))
        return out


def relocate(image, memory, base):
    """Applies the relative relocations of image in a process loaded at base."""
    relocs = sorted(image.relocations())
    for _, _, _, va, _, _, memsz, _ in image.of_type(PT_LOAD):
        mine = [(o, a) for o, a in relocs if va <= o < va + memsz]
        if not mine:
            continue
        low, high = mine[0][0], mine[-1][0] + 8
        block = bytearray(memory.read(base + low, high - low))
        for off, addend in mine:
            struct.pack_into("<Q", block, off - low, (base + addend) & ((1 << 64) - 1))
        memory.write(base + low, bytes(block))
