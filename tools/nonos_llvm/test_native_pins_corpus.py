# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The shared corpus of pin note shapes (adr/0008, the tests page) and the
pins step of tools/nonos-native-check reading each back with no table:
the corpus file is what pin_corpus.py makes, and each shape gets its
verdict under mawk and gawk. Three shapes no kernel reader is held to: a
pin note in a section that is loaded, one inside a PT_LOAD, and a program
header past the file, each refused. Every guard of the reading fails
under its planted revert, caught by the shapes named beside it."""

import shutil
import struct
import tempfile
import unittest
from pathlib import Path

from nonos_llvm import pin_corpus
from nonos_llvm.pin_check import AWKS, arch_of, check, copy

TRAPS = pin_corpus.TRAPS[62]
ONE = pin_corpus.note(pin_corpus.desc(TRAPS))


def moved(data, at, *values):
    """data with the eight-byte words from byte at set to values."""
    data = bytearray(data)
    struct.pack_into(f"<{len(values)}Q", data, at, *values)
    return bytes(data)


# The first PT_LOAD (its offset at byte 72, its sizes at 96) over the
# whole file, or moved past it.
WHOLE = moved(pin_corpus.elf([(ONE, 0)]), 96, *[len(pin_corpus.elf([(ONE, 0)]))] * 2)
# PIN_MAX and one more traps, each pinned.
MANY = pin_corpus.elf([(pin_corpus.note(pin_corpus.desc(range(0x1100, 0x1100 + 2 * 4097, 2))), 0)],
                      code=b"\x0f\x05" * 4097)
EXTRA = {"loaded-section": pin_corpus.elf([(ONE, 2)]), "inside-a-load": WHOLE, "past-max": MANY,
         "header-past-file": moved(pin_corpus.elf([(ONE, 0)]), 72, 0x10000)}
PLANTS = {
    "another type taken": ("elf.awk", "|| type != 1397639504", "", ["another-type"]),
    "an owner of another size taken": ("elf.awk", 'name != "NONOS@" ||', "", ["owner-of-5", "owner-of-7", "owner-of-8"]),
    "a note aligned to 8 taken": ("elf.awk", "|| g != 4", "", ["in-a-section-aligned-to-8"]),
    "a section of another alignment read": ("elf.awk", "if (g != 8 && g != 4)", "if (0)",
                                            ["beside-a-section-aligned-to-16"]),
    "a NONOS note of another form passed over": ("elf.awk", 'no("a NONOS note of another form at byte " at + p); exit',
                                                 "continue", ["beside-an-owner-of-7"]),
    "a note past its section read": ("elf.awk", "if (next_at > n)", "if (0)", ["size-past-section"]),
    "two loads on one page taken": ("elf.awk", "if (page(vaddr) <= top[j] &&", "if (0 &&", ["loads-share-a-page"]),
    "two segments that run within a page taken": ("elf.awk", "flags % 2 && run[j] &&", "0 &&", ["runs-within-a-page"]),
    "a section past the file read": ("elf.awk", "off < 0 || size < 0 || off + size > bytes", "off < 0",
                                     ["section-past-file"]),
    "another version taken": ("elf.awk", "byte[0] != 1 ||", "", ["another-version"]),
    "another machine taken": ("elf.awk", "le(2, 2) != machine + 0", "0", ["another-machine"]),
    "a count past PIN_MAX taken": ("elf.awk", "count > max + 0", "0", ["past-max"]),
    "an empty table taken": ("elf.awk", "count < 1 ||", "", ["empty-table"]),
    "a count the size does not hold taken": ("elf.awk", "if (n != 8 + 8 * count)", "if (0)",
                                             ["count-under-the-size"]),
    "the ascending test takes equal entries": ("elf.awk", "v <= last", "v < last", ["repeated"]),
    "the segment bound uses p_memsz": ("elf.awk", '"x %.0f %.0f %.0f\\n", off, filesz', '"x %.0f %.0f %.0f\\n", off, memsz', ["in-bss"]),
    "a segment that does not run read": ("elf.awk", "flags % 2 && filesz", "filesz", ["in-data"]),
    "a program header past the file taken": ("elf.awk", "off + filesz > bytes ||", "", ["header-past-file"]),
    "the bound takes a trap ending past it": ("code.awk", "a + need <= vaddr[r] + size[r]", "a < vaddr[r] + size[r]",
                                              ["one-byte-past"]),
    "the bytes are not compared": ("code.awk", "if (b[o + i] == 15 && b[o + i + 1] == 5)", "if (1)",
                                   ["not-a-trap"]),
    "the aarch64 word not compared": ("code.awk", "b[o] == 1 && b[o + 1] == 0 && b[o + 2] == 0 && b[o + 3] == 212", "1",
                                      ["aarch64-not-a-trap"]),
    "aarch64 alignment dropped": ("code.awk", 'if (arch == "aarch64" && a % 4)', "if (0)", ["aarch64-not-aligned"]),
    "two notes take the first": ("pins.sh", '"$work/found")" -eq 1 ]', '"$work/found")" -ge 1 ]',
                                 ["two", "two-sections"]),
    "a note in an image not position independent taken": ("pins.sh", '[ "$etype" = 3 ] ||', "true ||",
                                                          ["not-position-independent"]),
    "a note in a loaded section taken": ("pins.sh", '[ "$alloc" = 0 ] ||', "true ||", ["loaded-section"]),
    "a note inside a load taken": ("pins.sh", "{ found = 1 }", "{ found = 0 }", ["inside-a-load"]),
    "section headers of another size read": ("bytes.sh", '[ "$shsize" = 64 ] ||', "true ||", ["shentsize-wraps"]),
    "section headers past the file read": ("elf.awk", "if (n != count * 64)", "if (0)", ["shnum-wraps"]),
    "a string index in section 0 taken": ("elf.awk", "le(62, 2) == 65535 || ", "", ["shstrndx-extended"]),
    "section 0 not empty taken": ("elf.awk", "if (!k && (size || le(at + 40, 4)))", "if (0)", ["section-zero-not-empty"]),
    "more file bytes than memory taken": ("elf.awk", "if (filesz > memsz)", "if (0)", ["file-past-memory"]),
}


class Corpus(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp)
        self.shapes = {n: (v, b) for n, v, b in pin_corpus.read()}
        self.shapes.update({n: ("refuse", b) for n, b in EXTRA.items()})

    def verdicts(self, names, plant=None, awk="awk"):
        tools = copy(self.tmp, plant)
        out = {}
        for name in names:
            verdict, data = self.shapes[name]
            (self.tmp / name).write_bytes(data)
            r = check(tools, "pins", arch_of(data), self.tmp / name, awk=awk)
            out[name] = "take" if r.returncode == 0 else "refuse"
            if out[name] == "refuse":
                self.assertRegex(r.stderr, "^nonos-native-check: ", name)
        return out

    def test_the_corpus_is_what_pin_corpus_makes(self):
        self.assertEqual(pin_corpus.CORPUS.read_text(), pin_corpus.text())
        self.assertEqual([(n, v, b) for n, v, b in pin_corpus.read()], pin_corpus.shapes())
        names = [n for n, _, _ in pin_corpus.shapes()]
        self.assertEqual(len(names), len(set(names)))

    def test_each_shape_gets_its_verdict_under_each_awk(self):
        want = {n: v for n, (v, _) in self.shapes.items()}
        for awk in AWKS:
            self.assertEqual(self.verdicts(want, awk=awk), want, awk)

    def test_each_planted_revert_is_caught(self):
        for name, (path, now, before, shapes) in PLANTS.items():
            self.assertTrue(all(self.shapes[s][0] == "refuse" for s in shapes), name)
            got = self.verdicts(shapes, (path, now, before))
            self.assertIn("take", got.values(), f"{name} was not caught")


if __name__ == "__main__":
    unittest.main()
