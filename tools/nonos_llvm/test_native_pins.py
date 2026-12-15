# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The pin table of adr/0008 written by tools/nonos-native-check over a
built C library (NONOS_MUSL): for hello each syscall the disassembly
prints, under mawk and gawk, for --dev the probe ones too; with --traps,
the 0f 05 of a prefixed syscall; int $0x80, more than PIN_MAX traps or
traps.c refuse a table. After the strip, `pins` adds the note, read here
with no tool of the check: one, owner NONOS and type PINS, not loaded, as
the trust page lays it out, each pin on 0f 05 in a PF_X PT_LOAD, no
mapped byte moved (reverts: test_native_pins_plants.py)."""

import shutil
import struct
import tempfile
import unittest
from pathlib import Path

from nonos_llvm.pin_check import AWKS, check, copy, loads_of, note_of
from nonos_llvm.test_dev_probe_build import BUILT, MAIN, MUSL, OBJ, ROOT, run

PROGRAM = '#include <stdio.h>\nint main(void) { puts("pinned"); return 0; }\n'
OWN = ".text\n.globl _start\n_start: call f\n call g\n ret\n.type f, @function\nf: syscall\n.byte 0x66\nsyscall\nret\n" \
      ".size f, .-f\n.type g, @function\ng: {g}\n ret\n.size g, .-g\n"


def syscalls(exe):
    """Each address where llvm-objdump prints a syscall."""
    dis = run("llvm-objdump", "-d", "--no-show-raw-insn", exe, check=True).stdout
    rows = [line.split(":", 1) for line in dis.splitlines() if line.startswith(" ") and ":" in line]
    return [int(at, 16) for at, text in rows if text.strip() == "syscall"]


def table(path):
    """The addresses of a pin table file, past its `loads` line."""
    return [int(line, 16) for line in Path(path).read_text().splitlines() if not line.startswith("loads ")]


class Built:
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp)
        self.tools = copy(self.tmp)
        (self.tmp / "hello.c").write_text(PROGRAM)
        run(MUSL / "nonos-cc", self.tmp / "hello.c", "-o", self.tmp / "hello", check=True)

    def own(self, name, g="nop"):
        """A program of its own trap layer, f and g, linked by ld.lld, and
        `list`, which names its functions."""
        (self.tmp / f"{name}.s").write_text(OWN.format(g=g))
        run("clang", "-c", self.tmp / f"{name}.s", "-o", self.tmp / f"{name}.o", check=True)
        run("ld.lld", "-pie", "--no-dynamic-linker", self.tmp / f"{name}.o", "-o", self.tmp / name, check=True)
        (self.tmp / "list").write_text("_start\nf\ng\n")
        return self.tmp / name

    def stripped(self, awk="awk"):
        """hello.pins, the table of hello, and hello stripped."""
        r = check(self.tools, "program", "x86_64", self.tmp / "hello", MUSL, "--pins", self.tmp / "hello.pins", awk=awk)
        self.assertEqual(r.returncode, 0, r.stderr)
        run("llvm-strip", "-o", self.tmp / "hello.s", self.tmp / "hello", check=True)
        return self.tmp / "hello.s"


@unittest.skipUnless(BUILT, "a built C library and the LLVM tools")
class Pins(Built, unittest.TestCase):
    def test_the_table_is_each_syscall_the_disassembly_prints(self):
        for awk in AWKS:
            self.stripped(awk=awk)
            self.assertEqual(table(self.tmp / "hello.pins"), sorted(set(syscalls(self.tmp / "hello"))), awk)

    def test_the_note_after_the_strip_reads_as_the_trust_page_lays_it(self):
        before, pins = self.stripped().read_bytes(), table(self.tmp / "hello.pins")
        for awk in AWKS:
            shutil.copy(self.tmp / "hello.s", self.tmp / "noted")
            r = check(self.tools, "pins", "x86_64", self.tmp / "noted", self.tmp / "hello.pins", awk=awk)
            self.assertEqual(r.returncode, 0, r.stderr)
        after = (self.tmp / "noted").read_bytes()
        [((flags, off, size), (_, _, desc))] = [n for n in note_of(self.tmp / "noted") if n[1][:2] == (b"NONOS\0", 0x534E4950)]
        self.assertEqual(flags, 0)  # not SHF_ALLOC
        self.assertEqual(desc, struct.pack(f"<BBHI{len(pins)}Q", 1, 0, 62, len(pins), *pins))
        loads = loads_of(self.tmp / "noted")
        self.assertEqual(loads, loads_of(self.tmp / "hello.s"))
        for at, filesz, _, _ in loads:
            self.assertFalse(at < off + size and off < at + filesz)
            self.assertEqual(after[max(at, 64):at + filesz], before[max(at, 64):at + filesz])
        runs = [(at, filesz, vaddr) for at, filesz, vaddr, f in loads if f & 1]
        for pin in pins:
            at, _, vaddr = next(r for r in runs if r[2] <= pin and pin + 2 <= r[2] + r[1])
            self.assertEqual(after[at + pin - vaddr:at + pin - vaddr + 2], b"\x0f\x05")
        r = check(self.tools, "pins", "x86_64", self.tmp / "noted", self.tmp / "hello.pins")  # again: no change
        self.assertEqual((r.returncode, (self.tmp / "noted").read_bytes()), (0, after), r.stderr)
        self.assertEqual(check(self.tools, "pins", "x86_64", self.tmp / "noted").returncode, 0)

    def test_traps_pins_the_pair_of_a_prefixed_syscall(self):
        exe = self.own("own")
        r = check(self.tools, "program", "x86_64", exe, "--traps", self.tmp / "list", "--pins", self.tmp / "own.pins")
        self.assertEqual(r.returncode, 0, r.stderr)
        f = int(run("llvm-nm", exe, check=True).stdout.split(" t f")[0].split()[-1], 16)
        self.assertEqual(table(self.tmp / "own.pins"), [f, f + 3])

    def test_a_trap_that_makes_no_call_or_past_pin_max_refuses_a_table(self):
        for g, why in (("int $0x80", "is no syscall"), (".rept 4097\nsyscall\n.endr", "more than the 4096")):
            exe = self.own("own", g)
            self.assertEqual(check(self.tools, "program", "x86_64", exe, "--traps", self.tmp / "list").returncode, 0)
            r = check(self.tools, "program", "x86_64", exe, "--traps", self.tmp / "list", "--pins", self.tmp / "t")
            self.assertIn(why, r.stderr)
            self.assertFalse((self.tmp / "t").exists())

    def test_dev_pins_the_probe(self):
        (self.tmp / "main.c").write_text(MAIN)
        (self.tmp / "bin").mkdir()
        exe = self.tmp / "bin/cc-test"
        run(MUSL / "nonos-cc", self.tmp / "main.c", OBJ, "-o", exe, check=True)
        r = check(self.tools, "program", "x86_64", exe, MUSL, "--dev", "--pins", self.tmp / "dev.pins")
        self.assertEqual((r.returncode, table(self.tmp / "dev.pins")), (0, sorted(set(syscalls(exe)))), r.stderr)

    def test_traps_c_is_refused_and_no_table_written(self):
        run(MUSL / "nonos-cc", "-O2", ROOT / "tools/nonos_native_check/traps.c", "-o", self.tmp / "traps", check=True)
        r = check(self.tools, "program", "x86_64", self.tmp / "traps", MUSL, "--pins", self.tmp / "t")
        self.assertIn("traps into the kernel itself", r.stderr)
        self.assertFalse((self.tmp / "t").exists())


if __name__ == "__main__":
    unittest.main()
