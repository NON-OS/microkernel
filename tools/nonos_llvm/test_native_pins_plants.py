# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The pins step of tools/nonos-native-check refusing, on a built hello
program (adr/0008): a pin outside PF_X, one moved by a byte, a table
unsorted, repeated or past PIN_MAX, a line not an address, an image not
position independent, a second note unlike the first, a note added before
the strip, the file changed after the note, two notes, each leaving the
file as it was; each planted revert of the writing and adding caught."""

import os
import shutil
import sys
import unittest
from pathlib import Path

from nonos_llvm import pin_corpus
from nonos_llvm.pin_check import check, copy, loads_of
from nonos_llvm.test_dev_probe_build import BUILT, MUSL, run
from nonos_llvm.test_native_pins import Built, table

# llvm-objcopy, then a change: PIN_WRAP=swap adds the note of PIN_SWAP in
# place of the one it is given, PIN_WRAP=flip turns the byte at PIN_FLIP.
WRAP = """import os, subprocess, sys
args, mode = sys.argv[1:], os.environ.get("PIN_WRAP")
if mode == "swap" and args[0] == "--add-section":
    open(args[1].split("=", 1)[1], "wb").write(open(os.environ["PIN_SWAP"], "rb").read())
subprocess.run(["llvm-objcopy", *args], check=True)
if mode == "flip" and args[0] == "--set-section-alignment":
    data = bytearray(open(args[-1], "rb").read())
    data[int(os.environ["PIN_FLIP"])] ^= 0xFF
    open(args[-1], "wb").write(data)
"""
PLANTS = {
    "the prefix of a syscall not passed over": ("code.awk", "&& prefix(b[o + i])", "&& 0"),
    "a table past PIN_MAX written": ("table.sh", '[ "$count" -le "$PIN_MAX" ]', "true"),
    "a trap of the library pinned": ("traps.awk", 'side == "program" && at', "at"),
    "the loads not compared after the note is added": ("pins.sh", 'same "$work/kept"', "true"),
    "another note in the file taken": ("pins.sh", 'cmp -s "$work/record" "$work/made" ||', "true ||"),
    "a line of the table not an address read": ("note.awk", "$0 !~ /^0x[0-9a-f]+$/ ||", ""),
}


def code_at(path, address):
    """The offset in the file at path of the byte at address."""
    return next(at + address - vaddr for at, filesz, vaddr, _ in loads_of(path) if vaddr <= address < vaddr + filesz)


@unittest.skipUnless(BUILT, "a built C library and the LLVM tools")
class Refused(Built, unittest.TestCase):
    def pins(self, exe, lines, tools=None, env=None):
        """Whether the pins step takes a copy of exe with the table `lines`."""
        head = (self.tmp / "hello.pins").read_text().splitlines()[:1]
        (self.tmp / "t").write_text("".join(f"{x}\n" for x in head + list(lines)))
        shutil.copy(exe, self.tmp / "copy")
        r = check(tools or self.tools, "pins", "x86_64", self.tmp / "copy", self.tmp / "t", env=env)
        if r.returncode:
            self.assertEqual((self.tmp / "copy").read_bytes(), Path(exe).read_bytes(), r.stderr)
            self.assertRegex(r.stderr, "^nonos-native-check: ")
        return r.returncode == 0

    def patched(self, path, name, at, new):
        data = bytearray(Path(path).read_bytes())
        data[at:at + len(new)] = new
        (self.tmp / name).write_bytes(data)
        return self.tmp / name

    def cases(self, tools):
        """For each case, whether it was refused, as it must be."""
        exe, pins = self.stripped(), [f"0x{p:x}" for p in table(self.tmp / "hello.pins")]
        out = [not self.pins(exe, ["0x40"] + pins[1:], tools), not self.pins(exe, [hex(int(pins[0], 16) + 1)], tools),
               not self.pins(exe, pins[::-1], tools), not self.pins(exe, pins[:1] * 2, tools),
               not self.pins(exe, [f"0x{0x100000 + i:x}" for i in range(4097)], tools),
               not self.pins(exe, ["0X" + pins[0][2:]] + pins[1:], tools)]
        out.append(not self.pins(self.patched(exe, "exec", 16, b"\2"), pins, tools))
        self.assertTrue(self.pins(exe, pins, tools))
        shutil.copy(self.tmp / "copy", self.tmp / "noted")
        out.append(not self.pins(self.tmp / "noted", pins[:-1], tools))
        shutil.copy(self.tmp / "hello", self.tmp / "early")
        self.assertTrue(self.pins(self.tmp / "early", pins, tools))
        run("llvm-strip", self.tmp / "copy", check=True)
        out.append(check(tools, "pins", "x86_64", self.tmp / "copy").returncode != 0)
        changed = self.patched(self.tmp / "noted", "changed", code_at(self.tmp / "noted", int(pins[0], 16)), b"\x90\x90")
        out.append(check(tools, "pins", "x86_64", changed).returncode != 0)
        (self.tmp / "n.bin").write_bytes(pin_corpus.note(pin_corpus.desc([int(p, 16) for p in pins])))
        run("llvm-objcopy", "--add-section", f".note.b={self.tmp / 'n.bin'}", self.tmp / "noted", self.tmp / "two",
            check=True)
        out.append(check(tools, "pins", "x86_64", self.tmp / "two").returncode != 0)
        # The note of the table but for the padding of its owner.
        (self.tmp / "pad.bin").write_bytes((self.tmp / "n.bin").read_bytes().replace(b"NONOS\0\0\0", b"NONOS\0XY"))
        run("llvm-objcopy", "--add-section", f".note.nonos.pins={self.tmp / 'pad.bin'}", exe, self.tmp / "pad", check=True)
        out.append(not self.pins(self.tmp / "pad", pins, tools))
        return out + self.written(tools) + self.added(tools, exe, pins)

    def written(self, tools):
        """int $0x80, PIN_MAX and one syscalls, a prefixed one, and hello."""
        out = []
        for g, ok in (("int $0x80", False), (".rept 4097\nsyscall\n.endr", False), ("nop", True)):
            exe = self.own("own", g)
            r = check(tools, "program", "x86_64", exe, "--traps", self.tmp / "list", "--pins", self.tmp / "o")
            out.append((r.returncode == 0) == ok)
        r = check(tools, "program", "x86_64", self.tmp / "hello", MUSL, "--pins", self.tmp / "h")
        return out + [r.returncode == 0 and table(self.tmp / "h") == table(self.tmp / "hello.pins")]

    def added(self, tools, exe, pins):
        """A note added by an objcopy that changes code or adds fewer pins."""
        (self.tmp / "wrap.py").write_text(WRAP)
        (self.tmp / "swap").write_bytes(pin_corpus.note(pin_corpus.desc([int(p, 16) for p in pins[:-1]])))
        wrap = f"{sys.executable} {self.tmp / 'wrap.py'}"
        (self.tmp / "objcopy").write_text(f"#!/bin/sh\nexec {wrap} \"$@\"\n")
        os.chmod(self.tmp / "objcopy", 0o755)
        env = {"NONOS_OBJCOPY": str(self.tmp / "objcopy"), "PIN_SWAP": str(self.tmp / "swap")}
        flip = {**env, "PIN_WRAP": "flip", "PIN_FLIP": str(next(at for at, _, _, f in loads_of(exe) if f & 1))}
        return [not self.pins(exe, pins, tools, flip), not self.pins(exe, pins, tools, {**env, "PIN_WRAP": "swap"})]

    def test_each_refusal_holds_and_each_planted_revert_is_caught(self):
        held = self.cases(self.tools)
        self.assertEqual(held, [True] * len(held))
        for name, plant in PLANTS.items():
            self.assertNotEqual(self.cases(copy(self.tmp / "planted", plant)), held, f"{name} was not caught")


if __name__ == "__main__":
    unittest.main()
