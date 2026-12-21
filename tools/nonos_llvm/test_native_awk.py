# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The two awk readers of tools/nonos-native-check on text shaped as the
LLVM tools print it, with no toolchain: sections.awk reads each flag from
its own line, a bit past 53 too, a bit no line names as +, and a record
out of shape as a section ?; traps.awk reads a label that starts with a
space, or holds none, as one word, and code under no label it can read as
a function ?, so its code is scanned. Each guard fails under its planted revert."""

import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

PARTS = Path(__file__).resolve().parents[1] / "nonos_native_check"


BITS = {"SHF_WRITE": 0x1, "SHF_ALLOC": 0x2, "SHF_EXECINSTR": 0x4, "SHF_MERGE": 0x10, "SHF_STRINGS": 0x20,
        "SHF_GROUP": 0x200}


def record(name, flags, value=None, kind="SHT_PROGBITS (0x1)"):
    value = value or hex(sum(BITS[f] for f in flags))
    lines = ["  Section {", "    Index: 1", f"    Name: {name} (5)", f"    Type: {kind}",
             f"    Flags [ ({value})"]
    return lines + [f"      {f} ({hex(BITS[f])})" for f in flags] + ["    ]", "    Size: 1", "  }"]


NULL = ["  Section {", "    Index: 0", "    Name:  (0)", "    Type: SHT_NULL (0x0)", "    Flags [ (0x0)",
        "    ]", "  }"]
WAX = ["SHF_WRITE", "SHF_ALLOC", "SHF_EXECINSTR"]
# The low bits past 53 of an awk number: the hex value alone loses W and X.
HIGH = NULL + record(".comment", WAX, "0x8000000000000007")
# A name holds a new line and, after it, lines shaped as a record.
FORGED = NULL + record(".comment (5)\n    Type: SHT_PROGBITS (0x1)\n    Flags [ (0x0)\n    ]\n  }\n"
                       "  Section {\n    Index: 9\n    Name: .comment", ["SHF_ALLOC"])
ONE = record(".comment", ["SHF_ALLOC"])
TWO_NAMES = NULL + ONE[:4] + ONE[2:]
TAIL = NULL + record(".comment (5)\nmore", ["SHF_ALLOC"])
GROUP = NULL + record(".text", ["SHF_ALLOC", "SHF_EXECINSTR", "SHF_GROUP"])
# A bit readelf has no name for, so no line: the value holds it alone.
UNNAMED = NULL + record(".text", ["SHF_ALLOC", "SHF_EXECINSTR"], "0x100006")
# Code under a label with a new line in it: the label line is not one.
# The aarch64 build attributes as llvm-readelf 21 prints them, and a number beside.
ATTRS, OTHER = (NULL + record(".ARM.attributes", [], "0x0", f"Unknown ({n})") for n in ("0x70000003", "0x7000000f"))
LOST = ["Disassembly of section .evil:", "", "0000000000001000 <e2", "", "x>:", "    1000:\tsyscall"]

SECTIONS = "sections.awk"
TRAPS = "traps.awk"
PLANTS = {
    "a flag line read as another": (SECTIONS, 'f[($1 in map) ? map[$1] : "+"] = 1',
                                          'f["+"] = 1'),
    "the type after a name not held": (SECTIONS, "typed && !/^    Type:", "0 && !/^    Type:"),
    "any unnamed type taken": (SECTIONS, "Unknown \\(0x70000003\\)", "Unknown \\(0x7[0-9a-f]+\\)"),
    "two names in a record taken": (SECTIONS, "if (!open || names != 1 || lists != 1) bad()",
                                    "if (!open || lists != 1) bad()"),
    "the count of records not held": (SECTIONS, "records != headers + 0 ||", ""),
    "an unknown flag taken as none": (SECTIONS, '? map[$1] : "+"] = 1', '? map[$1] : "A"] = 1'),
    "a bit no line names taken": (SECTIONS, 'if (named != value) f["+"] = 1', ""),
    "code under no label skipped": (TRAPS, 'name == "" {\n\tname = "?"', 'name == "" { next }\nname == "-" {\n\tname = "?"'),
    "a label read to its first space": (TRAPS, 'name = $0\n\tsub(/^[0-9a-f]+ </, "", name)',
                                        'name = $2\n\tsub(/^</, "", name)'),
    "a name of two words": (TRAPS, 'gsub(/[^!-~]/, "?", name)', ""),
}


class Awk(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp)
        shutil.copytree(PARTS, self.tmp / "parts")

    def plant(self, name):
        path, now, before = PLANTS[name]
        text = (self.tmp / "parts" / path).read_text()
        self.assertEqual(text.count(now), 1, now)
        (self.tmp / "parts" / path).write_text(text.replace(now, before))

    def awk(self, script, text, trap=None, *args):
        (self.tmp / "in").write_text("\n".join(text) + "\n")
        given = ["-v", trap] if trap else []
        return subprocess.run(["awk", *given, "-f", self.tmp / "parts" / script, *args, self.tmp / "in"],
                              capture_output=True, text=True, check=True).stdout.splitlines()

    def sections(self, lines, headers=None):
        return self.awk(SECTIONS, lines, f"headers={headers or sum(x == '  Section {' for x in lines)}")

    def test_each_flag_read_from_its_line(self):
        self.assertEqual(self.sections(HIGH), ["WAX+ .comment"])
        self.assertEqual(self.sections(GROUP), ["AX+ .text"])
        self.assertEqual(self.sections(UNNAMED), ["AX+ .text"])
        self.assertEqual(self.sections(NULL + record(".text", ["SHF_ALLOC", "SHF_EXECINSTR"])), ["AX .text"])
        self.assertEqual(self.sections(NULL + record(".comment x", [])), ["- .comment x"])

    def test_a_record_out_of_shape_is_a_section_named_ask(self):
        self.assertEqual(self.sections(ATTRS), ["- .ARM.attributes"])
        for lines, headers in ((FORGED, 2), (TWO_NAMES, 2), (TAIL, 2), (HIGH, 3), (OTHER, 2)):
            self.assertIn("+ ?", self.sections(lines, headers), lines)

    def traps(self, dis):
        return self.awk(TRAPS, dis, "trap=syscall", "side=program")

    def test_a_label_with_a_space_or_none_is_scanned(self):
        for label, name in (("< hidden>:", "?hidden"), ("<a b>:", "a?b"), ("<>:", "?")):
            dis = [f"0000000000001000 {label}", "    1000:\tsyscall", "    1002:\tretq"]
            self.assertEqual(self.traps(dis), [f"own {name}"], label)
        self.assertEqual(self.traps(LOST), ["own ?"])

    def test_each_planted_revert_is_caught(self):
        cases = {SECTIONS: (lambda: (self.sections(HIGH), self.sections(GROUP), self.sections(ATTRS),
                                     [self.sections(x, h) for x, h in ((FORGED, 2), (TWO_NAMES, 2), (TAIL, 2), (HIGH, 3), (OTHER, 2))])),
                 TRAPS: (lambda: [self.traps([f"0000000000001000 {label}", "    1000:\tsyscall"])
                                  for label in ("< hidden>:", "<a b>:", "<>:")] + [self.traps(LOST)])}
        for name, (path, _, _) in PLANTS.items():
            held = cases[path]()
            self.plant(name)
            self.assertNotEqual(cases[path](), held, f"{name} was not caught")
            shutil.rmtree(self.tmp / "parts")
            shutil.copytree(PARTS, self.tmp / "parts")


if __name__ == "__main__":
    unittest.main()
