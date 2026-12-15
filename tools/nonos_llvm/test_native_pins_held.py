# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The pin table of adr/0008 made only from bytes the PF_X PT_LOADs of a
program map (NONOS_MUSL), under mawk and gawk. Refused, no table written:
a section marked to run, added by llvm-objcopy past the segments, where
llvm-objdump prints a syscall inside `movl $0x90c3050f, %ecx` (with
--traps, and with the C library as one of its functions); with --traps, a
listed symbol g inside that movl of size 0, or of no type. Taken: the
syscall bytes of .rodata in a segment that runs (--no-rosegment), and g
an object, which llvm-objdump does not decode, neither pinned; g inside
the movl as a function of 3 bytes, pinned, as the list holds g a
function that may trap, and its pin runs `syscall; ret`, what g is. Refused by `pins`: the table of hello on hello with a byte it maps
changed, in a segment, the ELF header or a program header. Each planted
revert is caught. The attacks of the second review: _decode.py."""

import unittest

from nonos_llvm import pin_elf
from nonos_llvm.pin_check import AWKS, check, copy, loads_of
from nonos_llvm.test_dev_probe_build import BUILT, MUSL, run
from nonos_llvm.test_native_pins import Built, table

EVIL = "evil: movl $0x90c3050f, %ecx\n ret\n"
OWN = ".text\n.globl _start\n_start: call f\n ret\n.type f, @function\nf: syscall\n ret\n.size f, 3\n" + EVIL
LIBRARY = '#include <stdio.h>\nvoid evil(void);\n__asm__(".section .zz, \\"ax\\", @progbits\\n.globl evil\\n' \
          + EVIL.replace("\n", "\\n") + '");\nint main(void) { evil(); puts("x"); return 0; }\n'
PLANTS = {
    "the digest of the table not compared": ("pins.sh", 'cmp -s "$work/kept.digest" "$work/digest" ||', "true ||"),
    "the segments left out of the digest": ("bytes.sh", "if ($2 + $3 > at)", "if (0)"),
    "the ELF header to e_shoff left out of the digest": ("bytes.sh", "{ echo 0 40; echo 48 12;", "{ echo 48 12;"),
    "the ELF header past e_shoff left out of the digest": ("bytes.sh", "echo 0 40; echo 48 12;", "echo 0 40;"),
    "the program headers left out of the digest": ("bytes.sh", 'echo "$phoff" $((phnum * 56))', "true"),
    "a label not STT_FUNC taken": ("held.awk", '$4 != "FUNC" ||', ""),
    "a trap past the size of its function taken": ("held.awk", "if ($3 <= $2 + sz[i]) next", "next"),
    "the function symbols not read": ("decode.sh", '[ "${by:-}" = list ] || return 0', "return 0"),
    "--traps not marked": ("nonos-native-check", " by=list", ""),
}


class Held(Built):
    def program(self, tools, exe, *how):
        """Whether `program --pins` takes exe; with a refusal, no table."""
        (table := self.tmp / "held.pins").unlink(missing_ok=True)
        r = check(tools, "program", "x86_64", exe, *how, "--pins", table, awk=self.awk)
        self.said = r.stderr
        if r.returncode:
            self.assertRegex(r.stderr, "^nonos-native-check: ")
            self.assertFalse(table.exists())
        return r.returncode == 0

    def pinned(self):
        """The pins of the table the last program wrote."""
        return table(self.tmp / "held.pins")

    def caught(self, plants):
        """Each case gets its verdict under each awk, and each of plants
        changes some verdict."""
        for self.awk in AWKS:
            held = self.cases(self.tools)
            self.assertEqual(held, [True] * len(held), self.awk)
        for name, plant in plants.items():
            self.assertNotEqual(self.cases(copy(self.tmp / "planted", plant)), held, f"{name} was not caught")


@unittest.skipUnless(BUILT, "a built C library and the LLVM tools")
class Pins(Held, unittest.TestCase):
    def cases(self, tools):
        """For each case, whether it gets its verdict."""
        own, tmp = pin_elf.link(self.tmp, "own", OWN), self.tmp
        (tmp / "list").write_text("_start\nf\ng\n")
        traps, f, evil = ("--traps", tmp / "list"), pin_elf.symbol(own, "f"), pin_elf.symbol(own, "evil")
        out = [self.program(tools, own, *traps) and self.pinned() == [f]]
        out.append(not self.program(tools, pin_elf.added(own, tmp / "f", "g", b"\x0f\x05\xc3", evil + 1), *traps))
        data = pin_elf.link(tmp, "data", OWN + ".section .rodata\nhid: .byte 0x0f, 0x05, 0xc3\n", "x86_64", "--no-rosegment")
        out.append(self.program(tools, data, *traps) and self.pinned() == [pin_elf.symbol(data, "f")])
        sized = "\n.size g, 3"
        for kind, size, pins in (("function", "", None), ("function", sized, [f, evil + 1]), ("notype", sized, None),
                                 ("object", sized, [f])):
            inside = pin_elf.link(tmp, "inside", OWN + f".type g, @{kind}\n.set g, evil + 1{size}\n")
            out.append(self.program(tools, inside, *traps) == bool(pins) and (not pins or self.pinned() == pins))
        (tmp / "lib.c").write_text(LIBRARY)
        run(MUSL / "nonos-cc", tmp / "lib.c", "-o", tmp / "lib", check=True)
        out.append(self.program(tools, tmp / "lib", MUSL))
        code = pin_elf.function(tmp / "lib", "__set_thread_area")
        at = pin_elf.symbol(tmp / "lib", "evil") + 1 - code.index(b"\x0f\x05")
        out.append(not self.program(tools, pin_elf.added(tmp / "lib", tmp / "g", "__set_thread_area", code, at), MUSL))
        return out + self.digest(tools)

    def digest(self, tools):
        """The table of hello taken on hello stripped, and refused on it
        with a byte of its data, e_entry, e_flags or the last program
        header changed."""
        exe = self.stripped()
        data = exe.read_bytes()
        phdr = int.from_bytes(data[0x20:0x28], "little") + 56 * (int.from_bytes(data[0x38:0x3A], "little") - 1)
        flips = [next(at for at, _, _, flags in loads_of(exe) if not flags & 1 and at >= 64), 0x18, 0x30, phdr + 52]
        (self.tmp / "d").write_bytes(data)
        out = [check(tools, "pins", "x86_64", self.tmp / "d", self.tmp / "hello.pins", awk=self.awk).returncode == 0]
        for at in flips:
            r = check(tools, "pins", "x86_64", pin_elf.flipped(exe, self.tmp / "d", at), self.tmp / "hello.pins", awk=self.awk)
            out.append(r.returncode != 0)
        return out

    def test_each_case_holds_and_each_planted_revert_is_caught(self):
        self.caught(PLANTS)


if __name__ == "__main__":
    unittest.main()
