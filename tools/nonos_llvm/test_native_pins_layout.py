# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Each trap held from its label, on x86_64, under mawk and gawk (adr/0008,
the fourth review of unit 1). Taken, each with the pins of f alone: the
layout of a Go program, headers and notes in the segment that runs (a
build id and .note.go.buildid), zero padding and data behind a jmp; the
layout of OpenSSL, constants and a string in .text; `lock cmpxchg`; a
segment that ends in a prefix; zero padding between two sections. The
attacks of the third review: a lone 0x66 at the end of one section, so
that the CPU reads a syscall of g in the next inside a movl, refused with
g of no type, taken with g a listed function (its pin runs what g is);
that again with a copy of __set_thread_area of the C library, taken.
Refused, no table written: a section g that llvm-objdump reads at the
offset of f and prints at h, the same lengths, other code; a section e
read at the offset of n, printed at evil, its syscall inside the
movl from evil; a syscall after a byte decoded as `<unknown>`. Each
planted revert is caught."""

import unittest

from nonos_llvm import pin_elf
from nonos_llvm.test_dev_probe_build import BUILT, MUSL, run
from nonos_llvm.test_native_pins_decode import FUNC
from nonos_llvm.test_native_pins_held import Held

START = ".globl _start\n_start: call f\n ret\n" + FUNC.format("f", "syscall\n ret")
HIDDEN = '.section .foo,"ax",@progbits\n.p2align 0\n' + START + 'evil: .byte 0x66\n' \
         '.section .goo,"ax",@progbits\n.p2align 0\n{}g: .byte 0xb8,0xaa,0xbb,0xb8,0xdd,0x0f,0x05,0xee\n ret\n.size g, 9\n'
LIBRARY = '#include <stdio.h>\n__asm__(".section .foo, \\"ax\\", @progbits\\n.p2align 0\\nevil: .byte 0x66\\n' \
          '.section .goo, \\"ax\\", @progbits\\n.p2align 0\\n__set_thread_area: .byte {}\\n");\n' \
          'int main(void) {{ puts("x"); return 0; }}\n'
GO = '.section .note.go.buildid,"a",@note\n.p2align 2\n.long 4, 8, 4\n.asciz "Go"\n.byte 0\n.ascii "buildid!"\n' \
     ".text\n" + FUNC.format("sig", "jmp 1f\n.byte 0x06, 0x0f, 0xde, 0xad, 0xbe, 0xef\n1: ret") + \
     "nop\n.balign 16, 0\n" + START
OPENSSL = ".text\n" + START + FUNC.format("bn", "ret\n.p2align 6\n.quad 0xddafa6, 0x0f05c3\n.asciz \"CRYPTOGAMS\"") + \
          FUNC.format("x25519", "ret\n.byte 0x0f\n.long 0x00ddafa6\n.byte 5")
SHIFT = ".text\n.globl _start\n_start: call f\n ret\n" + FUNC.format("f", "movl $0x4254534d, %eax\n syscall\n ret") + \
        FUNC.format("n", "nop\n syscall\n ret") + FUNC.format("evil", "movl $0x90c3050f, %ecx\n ret") + \
        FUNC.format("h", "movl $0x4254534d, %ecx\n syscall\n ret") + ".set g, h\n.set e, evil\n"
DELTA = ("held.awk", "o - a == off[r] - vaddr[r] && ", "")
PLANTS = {
    "a section read at another offset than its segment maps": DELTA,
    "an <unknown> byte stepped over": ("held.awk", 'word[at] != "<unknown>" && ', ""),
    "a trap inside an instruction of the code from its label taken": [DELTA, ("held.awk", "if (at != t)", "if (0)")],
    "each trap walked from itself, not from its label": ("traps.awk", "length($1) - 1), base, name",
                                                         "length($1) - 1), hex(substr($1, 1, length($1) - 1)), name"),
}


@unittest.skipUnless(BUILT, "a built C library and the LLVM tools")
class Layout(Held, unittest.TestCase):
    def only_f(self, tools, exe, *how):
        """Whether exe is taken with the pin of f alone."""
        return self.program(tools, exe, *how) and self.pinned() == [pin_elf.symbol(exe, "f")]

    def cases(self, tools):
        """For each case, whether it gets its verdict."""
        tmp, link = self.tmp, pin_elf.link
        (tmp / "list").write_text("_start\nf\ng\nn\nh\ne\n")
        traps = ("--traps", tmp / "list")
        out = [self.only_f(tools, link(tmp, "go", GO, "x86_64", "--no-rosegment", "--build-id"), *traps),
               self.only_f(tools, link(tmp, "openssl", OPENSSL), *traps),
               self.only_f(tools, link(tmp, "lock", ".text\n" + START + "g: lock cmpxchgl %ecx, (%rdi)\n ret\n"), *traps),
               self.only_f(tools, link(tmp, "prefix", ".text\n" + START + "g: .byte 0x66\n"), *traps)]
        for fill in ("nop\n", ""):
            padded = ".text\n" + START + fill + '.section .t2,"ax",@progbits\n.p2align 6\ng: ret\n'
            out.append(self.only_f(tools, link(tmp, "padded", padded), *traps))
        out.append(not self.program(tools, link(tmp, "hidden", HIDDEN.format("")), *traps))
        hidden = link(tmp, "hidden", HIDDEN.format(".type g, @function\n"))
        out.append(self.program(tools, hidden, *traps) and self.pinned() == [pin_elf.symbol(hidden, x) + y
                                                                             for x, y in (("f", 0), ("g", 5))])
        code = pin_elf.function(MUSL / "sysroot/lib/libc.a", "__set_thread_area")
        (tmp / "lib.c").write_text(LIBRARY.format(",".join(str(b) for b in code)))
        run(MUSL / "nonos-cc", tmp / "lib.c", "-o", tmp / "lib", check=True)
        out.append(self.program(tools, tmp / "lib", MUSL) and
                   pin_elf.symbol(tmp / "lib", "__set_thread_area") + code.index(b"\x0f\x05") in self.pinned())
        return out + self.shifted(tools, traps)

    def shifted(self, tools, traps):
        """SHIFT taken; refused with a section g read at the offset of f,
        printed at h, and with a section e read at the offset of n, printed at evil;
        SHIFT with u, a syscall after `<unknown>`, refused."""
        shift = pin_elf.link(self.tmp, "shift", SHIFT)
        out = [self.program(tools, shift, *traps)]
        _, addr, off, _ = pin_elf.headers(shift.read_bytes())[".text"]
        for at, to, name, length in (("f", "h", "g", 8), ("n", "evil", "e", 4)):
            offset = off + pin_elf.symbol(shift, at) - addr
            code = shift.read_bytes()[offset:offset + length]
            g = pin_elf.added(shift, self.tmp / "s", name, code, pin_elf.symbol(shift, to), offset)
            out.append(not self.program(tools, g, *traps))
        (self.tmp / "list").write_text("_start\nf\ng\nn\nh\ne\nu\n")
        unknown = pin_elf.link(self.tmp, "unknown", SHIFT + FUNC.format("u", ".byte 6\n syscall\n ret"))
        return out + [not self.program(tools, unknown, *traps)]

    def test_each_case_gets_its_verdict_and_each_planted_revert_is_caught(self):
        self.caught(PLANTS)


if __name__ == "__main__":
    unittest.main()
