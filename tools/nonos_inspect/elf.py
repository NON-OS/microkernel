# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""An ELF64 file read with struct alone: its header, sections, segments and
dynamic flags, and what they say of W^X and RELRO. A file that is not a
little-endian ELF64, or that ends before what its header names, is refused
with the reason, never read in part."""

import hashlib
import struct
from dataclasses import dataclass, field

MACHINES = {62: "x86_64", 183: "aarch64", 243: "riscv64"}
PT_LOAD, PT_DYNAMIC, PT_GNU_RELRO, PT_GNU_STACK = 1, 2, 0x6474E552, 0x6474E551
PF_X, PF_W, PF_R = 1, 2, 4
SHF_WRITE, SHF_ALLOC, SHF_EXECINSTR = 1, 2, 4
SHT_NOBITS = 8
DT_FLAGS, DT_FLAGS_1, DT_BIND_NOW = 30, 0x6FFFFFFB, 24
DF_BIND_NOW, DF_1_NOW = 8, 1


class ElfError(ValueError):
    """Why a file is no ELF this reads."""


@dataclass(frozen=True)
class Section:
    name: str
    kind: int
    flags: int
    addr: int
    offset: int
    size: int

    @property
    def code(self):
        return bool(self.flags & SHF_EXECINSTR)

    @property
    def mode(self):
        return "r" + "w-"[not self.flags & SHF_WRITE] + "x-"[not self.flags & SHF_EXECINSTR] if self.flags & SHF_ALLOC else "---"


@dataclass(frozen=True)
class Segment:
    kind: int
    flags: int
    offset: int
    vaddr: int
    filesz: int
    memsz: int

    @property
    def mode(self):
        return "r-"[not self.flags & PF_R] + "w-"[not self.flags & PF_W] + "x-"[not self.flags & PF_X]


@dataclass
class Elf:
    data: bytes
    machine: str
    kind: int               # ET_EXEC 2, ET_DYN 3
    entry: int
    sections: list = field(default_factory=list)
    segments: list = field(default_factory=list)
    dynamic: dict = field(default_factory=dict)

    @property
    def sha256(self):
        return hashlib.sha256(self.data).hexdigest()

    @property
    def size(self):
        return len(self.data)

    def section(self, name):
        return next((s for s in self.sections if s.name == name), None)

    def code(self):
        """The sections of instructions."""
        return [s for s in self.sections if s.code and s.kind != SHT_NOBITS]

    @property
    def wx(self):
        """The loaded segments both writable and executable; none is W^X."""
        return [p for p in self.segments if p.kind == PT_LOAD and p.flags & PF_W and p.flags & PF_X]

    @property
    def relro(self):
        """none, partial (a RELRO segment) or full (that, and every binding at load)."""
        if not any(p.kind == PT_GNU_RELRO for p in self.segments):
            return "none"
        now = (self.dynamic.get(DT_FLAGS, 0) & DF_BIND_NOW or self.dynamic.get(DT_FLAGS_1, 0) & DF_1_NOW
               or DT_BIND_NOW in self.dynamic)
        return "full" if now else "partial"

    def at(self, addr):
        """The section that holds an address, and the offset in it."""
        for s in self.sections:
            if s.flags & SHF_ALLOC and s.addr <= addr < s.addr + s.size:
                return s, addr - s.addr
        return None, 0

    def file_offset(self, addr):
        for p in self.segments:
            if p.kind == PT_LOAD and p.vaddr <= addr < p.vaddr + p.filesz:
                return p.offset + addr - p.vaddr
        return None


def _take(data, fmt, at, what):
    size = struct.calcsize(fmt)
    if at < 0 or at + size > len(data):
        raise ElfError(f"the file ends at {len(data)} bytes, before {what} at {at}")
    return struct.unpack_from(fmt, data, at)


def read(data):
    """The Elf of `data`, or ElfError with the reason."""
    if len(data) < 16 or data[:4] != b"\x7fELF":
        raise ElfError("no ELF magic")
    if data[4] != 2:
        raise ElfError("not a 64-bit ELF")
    if data[5] != 1:
        raise ElfError("not little-endian")
    (kind, machine, _, entry, phoff, shoff, _, _, phentsize, phnum, shentsize, shnum,
     shstrndx) = _take(data, "<HHIQQQIHHHHHH", 16, "the header")
    if machine not in MACHINES:
        raise ElfError(f"machine {machine} is none of {', '.join(MACHINES.values())}")
    elf = Elf(bytes(data), MACHINES[machine], kind, entry)
    if phnum and phentsize < 56 or shnum and shentsize < 64:
        raise ElfError("a header table entry is shorter than ELF64 says")
    for i in range(phnum):
        k, flags, off, vaddr, _, filesz, memsz, _ = _take(data, "<IIQQQQQQ", phoff + i * phentsize, f"program header {i}")
        if k == PT_LOAD and off + filesz > len(data):
            raise ElfError(f"segment {i} runs past the end of the file")
        elf.segments.append(Segment(k, flags, off, vaddr, filesz, memsz))
    raw = []
    for i in range(shnum):
        raw.append(_take(data, "<IIQQQQIIQQ", shoff + i * shentsize, f"section header {i}"))
    names = b""
    if raw and shstrndx < len(raw):
        _, _, _, _, off, size, *_ = raw[shstrndx]
        if off + size > len(data):
            raise ElfError("the section names run past the end of the file")
        names = data[off:off + size]
    for i, (name, k, flags, addr, off, size, *_) in enumerate(raw):
        if k != SHT_NOBITS and off + size > len(data):
            raise ElfError(f"section {i} runs past the end of the file")
        end = names.find(b"\0", name)
        label = names[name:end if end >= 0 else None].decode("ascii", "replace") if name < len(names) else ""
        elf.sections.append(Section(label, k, flags, addr, off, size))
    for p in elf.segments:
        if p.kind == PT_DYNAMIC:
            for at in range(p.offset, p.offset + p.filesz - 15, 16):
                tag, value = _take(data, "<qQ", at, "a dynamic entry")
                if tag == 0:
                    break
                elf.dynamic[tag] = value
    return elf
