# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The string tables of tools/nonos-native-check (nonos_native_check/names.sh)
on an aarch64 object holding the build attributes clang 21 writes, whose type
readelf prints as Unknown (0x70000003): its string tables are still read, a
line break in one is still refused, as is a symbol table link or e_shstrndx
naming the attributes when they hold one, and an object with any other
unnamed type, or an x86_64 object with this one, is refused as unreadable.
Each guard fails under its planted revert, narrowing or widening."""

import shutil
import struct
import subprocess
import tempfile
import unittest
from pathlib import Path

PARTS = Path(__file__).resolve().parents[1] / "nonos_native_check"
CC = shutil.which("clang")
READELF = shutil.which("llvm-readelf")
# Sourced as tools/nonos-native-check sources it, with its fail and arch.
HOLD = r'''set -eu; READELF="$1" PARTS="$2" arch="$4"; work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
fail() { echo "$*"; exit 1; }; source "$PARTS/names.sh"; plain_names "$3"; echo taken'''
TEXT = '.text\n.globl main\nmain: ret\n'
ATTRS = '.section .ARM.attributes,"",%{}\n.byte {}\n'
BREAK = '.section .x,"",%0x3\n.ascii "a\\nb"\n'
NO_TABLE = "section records the check cannot read"
REFUSAL = "string table with a line break"
TYPE = '"Unknown","Value":1879048195'
NAMES = (("names.sh", TYPE, '"Unknown","Value":[0-9]+'),
         ("tables.awk", '\\"Value\\":1879048195', '\\"Value\\":[0-9]+'))
ARCHES = (("names.sh", '[ "$arch" != aarch64 ] || ', ""), ("tables.awk", 'if (arch == "aarch64") type', "type"))
# Each widening touches both files, as either one alone still refuses.
PLANTS = {
    "the attributes type dropped from the records": (("names.sh", f'|{TYPE})', ")"),),
    "the attributes type dropped from the tables": (("tables.awk", '|\\"Unknown\\",\\"Value\\":1879048195)', ")"),),
    "the attributes not read as a table": (("tables.awk", 'type = "SHT_AARCH64_ATTRIBUTES"', 'type = "SHT_NOBITS"'),),
    "any unnamed type a record": NAMES,
    "the attributes a record on every arch": ARCHES,
}
# Name, target, type and byte of the attributes, and how the headers are patched.
OBJECTS = (("attrs", "aarch64", "0x70000003", "0x41", None),
           ("broken", "aarch64", "0x70000003", "0x41", None),
           ("other", "aarch64", "0x7ffffff0", "0x41", None),
           ("x86", "x86_64", "0x70000003", "0x41", None),
           ("link", "aarch64", "0x70000003", "0x0a", "link"),
           ("shstr", "aarch64", "0x70000003", "0x0a", "shstr"))


def point_at_attrs(path, how):
    """The sh_link of the symbol table, or e_shstrndx, set to the attributes."""
    b = bytearray(path.read_bytes())
    shoff, = struct.unpack_from("<Q", b, 0x28)
    size, count = struct.unpack_from("<HH", b, 0x3a)
    types = [struct.unpack_from("<I", b, shoff + i * size + 4)[0] for i in range(count)]
    attrs = types.index(0x70000003)
    if how == "link":
        struct.pack_into("<I", b, shoff + types.index(2) * size + 40, attrs)
    else:
        struct.pack_into("<H", b, 0x3e, attrs)
    path.write_bytes(b)


@unittest.skipUnless(CC and READELF, "clang and llvm-readelf")
class Attributes(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp)
        shutil.copytree(PARTS, self.tmp / "parts")
        for name, arch, kind, byte, how in OBJECTS:
            src, obj = self.tmp / f"{name}.s", self.tmp / f"{name}.o"
            src.write_text(TEXT + ATTRS.format(kind, byte) + (BREAK if name == "broken" else ""))
            subprocess.run([CC, f"--target={arch}-linux-musl", "-c", src, "-o", obj], check=True)
            if how:
                point_at_attrs(obj, how)

    def said(self, name):
        arch = next(o[1] for o in OBJECTS if o[0] == name)
        out = subprocess.run(["bash", "-c", HOLD, "-", READELF, self.tmp / "parts", self.tmp / f"{name}.o", arch],
                             capture_output=True, text=True)
        return out.stdout.strip()

    def each(self):
        return [self.said(o[0]) for o in OBJECTS]

    def test_the_attributes_are_taken(self):
        self.assertEqual(self.said("attrs"), "taken")

    def test_a_line_break_beside_them_is_refused(self):
        self.assertIn(REFUSAL, self.said("broken"))

    def test_another_unnamed_type_is_refused(self):
        self.assertIn(NO_TABLE, self.said("other"))

    def test_the_type_on_x86_64_is_refused(self):
        self.assertIn(NO_TABLE, self.said("x86"))

    def test_a_table_named_at_the_attributes_is_read(self):
        for name in ("link", "shstr"):
            self.assertIn(REFUSAL, self.said(name), name)

    def test_each_planted_revert_is_caught(self):
        held = self.each()
        for name, edits in PLANTS.items():
            texts = {part: (PARTS / part).read_text() for part, _, _ in edits}
            planted = dict(texts)
            for part, now, before in edits:
                self.assertEqual(planted[part].count(now), 1, now)
                planted[part] = planted[part].replace(now, before)
            for part, text in planted.items():
                (self.tmp / "parts" / part).write_text(text)
            try:
                self.assertNotEqual(self.each(), held, f"{name} was not caught")
            finally:
                for part, text in texts.items():
                    (self.tmp / "parts" / part).write_text(text)

if __name__ == "__main__":
    unittest.main()
