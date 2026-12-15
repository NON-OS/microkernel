# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The pin table of adr/0008 on aarch64, for a program of its own trap
layer (--traps), under mawk and gawk: the table is the svc #0 of f,
taken by `pins` after the strip. Every instruction is the aligned word it
is wherever the CPU enters, so no decode is held there. Taken with the
pin of f alone: a word d4000001 in a literal pool its $d symbol marks as
data, which is never pinned; the program with its $x symbols removed, as
the Go linker writes none; the layout of a Go program, headers and notes
in the segment that runs, no $x and data behind a branch. Refused, no
table written: a section g over the pool word, g no function symbol; svc
#1 in f, which makes no call; a section g at host + 2 over the bytes
there, g a function of 8 bytes, whose svc word is not aligned. Each
planted revert is caught."""

import shutil
import tempfile
import unittest
from pathlib import Path

from nonos_llvm import pin_elf
from nonos_llvm.pin_check import check, copy
from nonos_llvm.test_dev_probe_build import TOOLS, run
from nonos_llvm.test_native_pins import table
from nonos_llvm.test_native_pins_held import Held

OWN = ".text\n.globl _start\n_start: bl f\n ret\n.type f, %function\nf: svc #0\n ret\n.size f, .-f\n"
POOL = OWN + " ldr x0, pool\npool: .word 0xd4000001\n"
GO = '.section .note.go.buildid,"a",%note\n.p2align 2\n.long 4, 8, 4\n.asciz "Go"\n.byte 0\n.ascii "buildid!"\n' \
     ".text\nsig: b 1f\n.word 0x00ddafa6, 0xdeadbeef\n1: ret\n" + OWN[6:]
HOST = ".p2align 2\nhost: .word 0x00010000, 0x0000d400\n ret\n.type g, %function\n.set g, host + 2\n.size g, 8\n"
PLANTS = {
    "a word other than svc #0 pinned": ("code.awk", "b[o] == 1 && b[o + 1] == 0 && b[o + 2] == 0 && b[o + 3] == 212", "1"),
    "a pin off a multiple of 4 taken": ("code.awk", 'if (arch == "aarch64" && a % 4)', "if (0)"),
}


@unittest.skipUnless(TOOLS and shutil.which("ld.lld") and shutil.which("llvm-objcopy"), "the LLVM tools")
class Arm(Held, unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp)
        self.tools = copy(self.tmp)

    def program(self, tools, exe, *how):
        """Whether `program --pins` takes exe for aarch64; with a refusal, no table."""
        (table_path := self.tmp / "held.pins").unlink(missing_ok=True)
        r = check(tools, "program", "aarch64", exe, *how, "--pins", table_path, awk=self.awk)
        self.said = r.stderr
        if r.returncode:
            self.assertRegex(r.stderr, "^nonos-native-check: ")
            self.assertFalse(table_path.exists())
        return r.returncode == 0

    def cases(self, tools):
        """For each case, whether it gets its verdict."""
        tmp = self.tmp
        (tmp / "list").write_text("_start\nf\ng\n")
        traps = ("--traps", tmp / "list")
        own = pin_elf.link(tmp, "own", OWN, "aarch64")
        out = [self.program(tools, own, *traps) and table(tmp / "held.pins") == [pin_elf.symbol(own, "f")]]
        if out[0]:
            run("llvm-strip", "-o", tmp / "stripped", own, check=True)
            out.append(check(tools, "pins", "aarch64", tmp / "stripped", tmp / "held.pins", awk=self.awk).returncode == 0)
        pool = pin_elf.link(tmp, "pool", POOL, "aarch64")
        out.append(self.only_f(tools, pool, *traps))
        run("llvm-objcopy", "--wildcard", "--strip-symbol=$x*", own, tmp / "bare", check=True)
        out.append(self.only_f(tools, tmp / "bare", *traps))
        go = pin_elf.link(tmp, "go", GO, "aarch64", "--no-rosegment", "--build-id")
        run("llvm-objcopy", "--wildcard", "--strip-symbol=$[xd]*", go, check=True)
        out.append(self.only_f(tools, go, *traps))
        data = pool.read_bytes()
        _, addr, off, _ = pin_elf.headers(data)[".text"]
        word = pin_elf.symbol(pool, "pool")
        at = off + word - addr
        out.append(not self.program(tools, pin_elf.added(pool, tmp / "over", "g", data[at:at + 4], word, at), *traps))
        out.append(not self.program(tools, pin_elf.link(tmp, "one", OWN.replace("svc #0", "svc #1"), "aarch64"), *traps))
        host = pin_elf.link(tmp, "host", OWN + HOST, "aarch64")
        _, addr, off, _ = pin_elf.headers(host.read_bytes())[".text"]
        at = pin_elf.symbol(host, "g")
        code = host.read_bytes()[off + at - addr:off + at - addr + 8]
        out.append(not self.program(tools, pin_elf.added(host, tmp / "odd", "g", code, at, off + at - addr), *traps)
                   and "is not a multiple of 4" in self.said)
        return out

    def only_f(self, tools, exe, *how):
        """Whether exe is taken with the pin of f alone."""
        return self.program(tools, exe, *how) and table(self.tmp / "held.pins") == [pin_elf.symbol(exe, "f")]

    def test_each_case_holds_and_each_planted_revert_is_caught(self):
        self.caught(PLANTS)


if __name__ == "__main__":
    unittest.main()
