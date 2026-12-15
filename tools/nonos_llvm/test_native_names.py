# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The string tables of tools/nonos-native-check (nonos_native_check/names.sh)
on files whose names are clean to the JSON of readelf: an object with a
string table that holds a new line, and a program whose .dynsym links to
such a table, which readelf does not read (it takes DT_STRTAB) and
objdump does, at an address of 16 digits too, in a table past 64 KiB
with more than 64 KiB of file after it, and one whose .dynsym links to no
section; an archive, a big or a thin one too, in place of a program.
All are refused, a program with symbol versions is taken, the same files with the tables as built
are taken, and each planted revert is caught."""

import os
import shutil
import struct
import tempfile
import unittest
from pathlib import Path

from nonos_llvm.test_dev_probe_build import BUILT, MUSL, ROOT, run

SOURCE = '.text\n.globl main\nmain: ret\n.section .x,"",@progbits\n.ascii "a\\nb"\n'
# A table past 64 KiB with its new line first, and 128 KiB of file after it:
# a pipe that ends early (tail | head | grep -q) loses the verdict of both.
BIG = SOURCE + '.zero 70000\n.section .y,"",@progbits\n.zero 131072\n'
REFUSAL = "string table with a line break"
NO_TABLE = "section records the check cannot read"
NEW_READ = ('od -An -v -tx1 -j "$at" -N "$size" "$f" > "$work/table.bytes" || fail "cannot read the table at $at of $f"\n'
            "\t\t\t# Every byte read to the end, no early exit for a pipe to lose.\n"
            "\t\t\t[ \"$(tr -s ' ' '\\n' < \"$work/table.bytes\" | grep -cxE '0a|0d' || true)\" = 0 ] ||")
OLD_READ = "! tail -c +\"$((at + 1))\" \"$f\" | head -c \"$size\" | od -An -v -tx1 | grep -Eqw '0a|0d' ||"
PLANTS = {
    "the bytes not read": ("names.sh", "grep -cxE '0a|0d'", "grep -cxE 'zz'"),
    "the bytes read by a pipe that ends early": ("names.sh", NEW_READ, OLD_READ),
    "an archive taken as a program": ("../nonos-native-check", 'elf "$file" ||', "true ||"),
    "a type in mixed case not read": ("names.sh", '"SHT_[A-Za-z0-9_]+"', '"SHT_[A-Z0-9_]+"'),
    "a string table not read": ("tables.awk", 'if (type == "SHT_STRTAB") want[i] = 1', ""),
    "a symbol table link not read": ("tables.awk", 'type == "SHT_DYNSYM") want[l[2] + 0] = 1',
                                     'type == "SHT_NONE") want[l[2] + 0] = 1'),
    "a link to no section taken": ("tables.awk", "if (!(i in types) || ", "if ("),
}


def patch(path, name, field, value):
    """Sets field (type, addr or link) of section `name` of the ELF64 at path."""
    data = bytearray(path.read_bytes())
    shoff, = struct.unpack_from("<Q", data, 0x28)
    size, count, names = struct.unpack_from("<HHH", data, 0x3A)
    table = [struct.unpack_from("<IIQQQQII", data, shoff + i * size) for i in range(count)]
    strings = data[table[names][4]:table[names][4] + table[names][5]]
    index = {bytes(strings[h[0]:strings.index(0, h[0])]).decode(): i for i, h in enumerate(table)}
    at = shoff + index[name] * size + {"type": 4, "addr": 16, "link": 40}[field]
    value = index[value] if isinstance(value, str) else value
    struct.pack_into("<Q" if field == "addr" else "<I", data, at, value)
    path.write_bytes(data)


@unittest.skipUnless(BUILT, "a built C library and the LLVM tools")
class Names(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp)
        (self.tmp / "x.s").write_text(SOURCE)
        run("clang", "-c", self.tmp / "x.s", "-o", self.tmp / "x.o", check=True)
        run(MUSL / "nonos-cc", self.tmp / "x.o", "-o", self.tmp / "x.elf", check=True)
        (self.tmp / "big.s").write_text(BIG)
        run("clang", "-c", self.tmp / "big.s", "-o", self.tmp / "big.o", check=True)
        run(MUSL / "nonos-cc", self.tmp / "big.o", "-o", self.tmp / "big.elf", check=True)
        for kind in ("gnu", "bigarchive"):
            run("llvm-ar", f"--format={kind}", "rc", self.tmp / f"{kind}.a", self.tmp / "x.elf", check=True)
        run("llvm-ar", "rc", "--thin", self.tmp / "thin.a", self.tmp / "x.elf", check=True)
        (self.tmp / "v.map").write_text("V1 { global: main; local: *; };\n")
        run(MUSL / "nonos-cc", self.tmp / "x.o", f"-Wl,--version-script={self.tmp / 'v.map'}", "-Wl,--export-dynamic",
            "-o", self.tmp / "v.elf", check=True)

    def check(self, *args, plant=None):
        tools = self.tmp / "tools"
        shutil.rmtree(tools, ignore_errors=True)
        shutil.copytree(ROOT / "tools/nonos_native_check", tools / "nonos_native_check")
        shutil.copy(ROOT / "tools/nonos-native-check", tools)
        if plant:
            path, now, before = PLANTS[plant]
            text = (tools / "nonos_native_check" / path).read_text()
            self.assertEqual(text.count(now), 1, now)
            (tools / "nonos_native_check" / path).write_text(text.replace(now, before))
        return run("bash", tools / "nonos-native-check", *args, env={**os.environ, "NONOS_NATIVE_PROVED": "1"})

    def cases(self, plant=None):
        obj = self.check("objects", "x86_64", self.tmp / "strtab.o", plant=plant)
        found = [REFUSAL in obj.stderr]
        for name in ("linked.elf", "wide.elf", "big.elf"):
            found.append(REFUSAL in self.check("program", "x86_64", self.tmp / name, MUSL, plant=plant).stderr)
        far = self.check("program", "x86_64", self.tmp / "far.elf", MUSL, plant=plant)
        archives = [self.check("program", "x86_64", self.tmp / f"{kind}.a", MUSL, plant=plant)
                    for kind in ("gnu", "bigarchive", "thin")]
        versions = self.check("program", "x86_64", self.tmp / "v.elf", MUSL, plant=plant)
        return found + [NO_TABLE in far.stderr, all("not one ELF program" in a.stderr for a in archives),
                        versions.returncode == 0]

    def test_a_table_with_a_new_line_is_refused_and_each_revert_caught(self):
        self.assertEqual(self.check("objects", "x86_64", self.tmp / "x.o").returncode, 0)
        self.assertEqual(self.check("program", "x86_64", self.tmp / "x.elf", MUSL).returncode, 0)
        shutil.copy(self.tmp / "x.o", self.tmp / "strtab.o")
        patch(self.tmp / "strtab.o", ".x", "type", 3)
        shutil.copy(self.tmp / "x.elf", self.tmp / "linked.elf")
        patch(self.tmp / "linked.elf", ".dynsym", "link", ".x")
        # An address of 16 digits moves the columns of `readelf -x`; the
        # bytes are read at their offset, so it changes nothing.
        shutil.copy(self.tmp / "linked.elf", self.tmp / "wide.elf")
        patch(self.tmp / "wide.elf", ".x", "addr", 0x1000000000000000)
        shutil.copy(self.tmp / "x.elf", self.tmp / "far.elf")
        patch(self.tmp / "far.elf", ".dynsym", "link", 999)
        patch(self.tmp / "big.elf", ".dynsym", "link", ".x")
        self.assertIn("SHT_GNU_verdef", run("llvm-readelf", "--elf-output-style=JSON", "-S", self.tmp / "v.elf").stdout)
        held = [True] * 7
        self.assertEqual(self.cases(), held)
        for name in PLANTS:
            self.assertNotEqual(self.cases(name), held, f"{name} was not caught")


if __name__ == "__main__":
    unittest.main()
