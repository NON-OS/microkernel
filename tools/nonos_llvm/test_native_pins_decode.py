# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The attacks of the second review of unit 1 of adr/0008 on the pin
table, under mawk and gawk, with the verdict each gets now that a trap is
held from its label, not from a decode of the whole segment. Refused, no
table written: .text marked not to run and a section of no symbol over
the bytes inside `movl $0x90c3050f, %ecx`; a syscall after `evil: .byte
0xb9` under a label of no type; the bytes of .text read from elsewhere
with other code of the same lengths; a section past its segment, and
that again with e_shnum 0 and the count in section 0. Taken, as no pin
comes from bytes outside a held function: a section of data over the
code; .text cut short of a syscall no section covers, not pinned. Taken,
as a copy of a function of the C library is that function: `movabs`
holding the bytes of __set_thread_area, pinned inside it. `pins` takes
the table of a program on it, with one more pin inside the movl as well
(a table is what `program` wrote; its digest binds it to the bytes), and
refuses it on another program. Each planted revert is caught; the
others: test_native_pins_layout.py."""

import struct
import unittest
from pathlib import Path

from nonos_llvm import pin_elf
from nonos_llvm.pin_check import check
from nonos_llvm.test_dev_probe_build import BUILT, MUSL, run
from nonos_llvm.test_native_pins_held import OWN, Held

FUNC = ".type {0}, @function\n{0}: {1}\n.size {0}, .-{0}\n"
TRUNCATED = ".text\n.globl _start\n_start: call f\n ret\n" + FUNC.format("f", "syscall\n ret") + \
            "evil: .byte 0xb9\n.size evil, 1\ng: syscall\n ret\n"
MOVABS = '#include <stdio.h>\nvoid evil(void);\n__asm__(".section .zz, \\"ax\\", @progbits\\n.globl evil\\n' \
         'evil: movabs $0xc3050f4254534db8, %rax\\n ret\\n");\nint main(void) { evil(); puts("x"); return 0; }\n'
PLANTS = {
    "a section past its segment read": ("held.awk", "o >= off[r] && o + s <= off[r] + size[r]", "1"),
    "no section marked to run read": ("elf.awk", "if (int(byte[at + 8] / 4) % 2 && size)", "if (0)"),
    "a count kept in section 0 taken": ("elf.awk", "(!le(60, 2) && le(40, 8))", "0"),
}


def extended(path, out):
    """path with e_shnum 0 and its count in sh_size of section 0."""
    data = bytearray(Path(path).read_bytes())
    shoff, = struct.unpack_from("<Q", data, 0x28)
    struct.pack_into("<Q", data, shoff + 32, struct.unpack_from("<H", data, 0x3C)[0])
    struct.pack_into("<H", data, 0x3C, 0)
    Path(out).write_bytes(data)
    return Path(out)


@unittest.skipUnless(BUILT, "a built C library and the LLVM tools")
class Decode(Held, unittest.TestCase):
    def cases(self, tools):
        """For each case, whether it gets its verdict."""
        own, tmp = pin_elf.link(self.tmp, "own", OWN), self.tmp
        (tmp / "list").write_text("_start\nf\ng\n")
        traps, f = ("--traps", tmp / "list"), pin_elf.symbol(own, "f")
        data = own.read_bytes()
        _, addr, off, size = pin_elf.headers(data)[".text"]
        evil = pin_elf.symbol(own, "evil")
        at = off + evil + 1 - addr
        out = [self.program(tools, own, *traps) and self.pinned() == [f]]
        hidden = pin_elf.changed(own, tmp / "x1", ".text", flags=2)
        out.append(not self.program(tools, pin_elf.added(hidden, tmp / "x1", "g", data[at:at + 3], evil + 1, at), *traps))
        over = pin_elf.added(own, tmp / "over", "seen", data[off:off + size], addr, off, "contents,readonly")
        out.append(self.program(tools, over, *traps) and self.pinned() == [f])
        tail = pin_elf.link(tmp, "tail", OWN + "h: syscall\n ret\n")
        short = pin_elf.changed(tail, tmp / "short", ".text", size=pin_elf.symbol(tail, "h") - addr)
        out.append(self.program(tools, short, *traps) and self.pinned() == [f])
        out.append(not self.program(tools, pin_elf.link(tmp, "cut", TRUNCATED), *traps))
        code = bytearray(data[off:off + size])
        code[evil - addr] = 0xB8  # movl to %eax, not %ecx: the same lengths, other code
        moved = pin_elf.added(pin_elf.changed(own, tmp / "moved", ".text", flags=2, kind=8), tmp / "moved", "g",
                              bytes(code), addr)
        out.append(not self.program(tools, moved, *traps))
        past = pin_elf.added(own, tmp / "past", "g", data[off + size:off + size + 16], addr + size, off + size)
        out.append(not self.program(tools, past, *traps))
        out.append(not self.program(tools, extended(past, tmp / "counted"), *traps))
        return out + self.library(tools) + self.another(tools, own, evil)

    def library(self, tools):
        """evil of MOVABS with a section __set_thread_area at evil + 2, the
        bytes there: the copy decodes as the function of the C library, so
        its syscall at evil + 7 is pinned."""
        tmp = self.tmp
        (tmp / "lib.c").write_text(MOVABS)
        run(MUSL / "nonos-cc", tmp / "lib.c", "-o", tmp / "lib", check=True)
        at = pin_elf.symbol(tmp / "lib", "evil") + 2
        _, zaddr, zoff, _ = pin_elf.headers((tmp / "lib").read_bytes())[".zz"]
        code = (tmp / "lib").read_bytes()[zoff + at - zaddr:zoff + at - zaddr + 8]
        lib = pin_elf.added(tmp / "lib", tmp / "g", "__set_thread_area", code, at, zoff + at - zaddr)
        return [self.program(tools, lib, MUSL) and at + 5 in self.pinned()]

    def another(self, tools, own, evil):
        """The table of own taken by `pins` on own stripped, and with one
        more pin, inside the movl; refused on another program."""
        table = self.tmp / "own.pins"
        if not self.program(tools, own, "--traps", self.tmp / "list"):
            return [False] * 3
        (self.tmp / "held.pins").replace(table)
        (self.tmp / "more.pins").write_text(table.read_text() + f"0x{evil + 1:x}\n")
        out = []
        for exe, name, ok in ((own, table, True), (own, self.tmp / "more.pins", True), (self.tmp / "tail", table, False)):
            run("llvm-strip", "-o", self.tmp / "stripped", exe, check=True)
            r = check(tools, "pins", "x86_64", self.tmp / "stripped", name, awk=self.awk)
            out.append((r.returncode == 0) == ok)
        return out

    def test_each_attack_gets_its_verdict_and_each_planted_revert_is_caught(self):
        self.caught(PLANTS)


if __name__ == "__main__":
    unittest.main()
