# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The section rules of the probe check (nonos_native_check/dev.sh), run
through its own unlisted and misflagged: the probe as clang builds it for
aarch64 with the branch protection of the C library (userland/nonos_musl/
build.sh), and objects holding the build attributes clang 21 writes, are
taken on aarch64; x86_64, which writes neither, refuses both sections; and
each is refused with any flags but its own. Each guard fails under its
planted revert."""

import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

PARTS = Path(__file__).resolve().parents[1] / "nonos_native_check"
CC = shutil.which("clang")
READELF = shutil.which("llvm-readelf")
FLAGS = ["-O2", "-fno-stack-protector", "-ffunction-sections", "-ffreestanding", "-DCASE=PROBE"]
# Sourced as tools/nonos-native-check sources it, after ARCH is set.
HOLD = r'''set -eu; arch="$1"; source "$2/dev.sh"
awk -v headers="$3" -f "$2/sections.awk" "$4" > "$4.flags"
unlisted "$4.flags" | sed "s/^/unlisted /"; misflagged "$4.flags" | sed "s/^/flags /"'''
# readelf 18 and 21 print this type as Unknown (0x70000003), as for clang 21.
ATTRS = '.section .ARM.attributes,"{}",%0x70000003\n.byte 0x41\n'
NOTE = '.section .note.gnu.property,"{}",%note\n.p2align 3\n.word 4, 16, 5\n.asciz "GNU"\n.word 0xc0000000, 4, 3, 0\n'
WRONG = {name: shape.format(flags) for name, shape, flags in (
    (".ARM.attributes(A)", ATTRS, "a"), (".ARM.attributes(AX)", ATTRS, "ax"), (".ARM.attributes(WA)", ATTRS, "aw"),
    (".note.gnu.property(-)", NOTE, ""), (".note.gnu.property(AX)", NOTE, "ax"), (".note.gnu.property(WA)", NOTE, "aw"))}
SECTIONS = '[ "$arch" != aarch64 ] || SECTIONS+=".note.gnu.property .ARM.attributes "'
PLANTS = {
    "the aarch64 sections dropped": (SECTIONS, SECTIONS.replace('[ "$arch" != aarch64 ]', "true")),
    "the aarch64 sections on every port": (SECTIONS, SECTIONS.replace('[ "$arch" != aarch64 ] || ', "")),
    "the attributes dropped": (SECTIONS, SECTIONS.replace(" .ARM.attributes", "")),
    "the note dropped": (SECTIONS, SECTIONS.replace(".note.gnu.property ", "")),
    "the note held to A dropped": ('\t\t.note.gnu.property) [ "$flags" = A ] || echo "$name($flags)" ;;\n', ""),
    "the attributes held to none dropped": ('\t\t.ARM.attributes) [ "$flags" = - ] || echo "$name($flags)" ;;\n', ""),
}


@unittest.skipUnless(CC and READELF, "clang and llvm-readelf")
class AarchSections(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp)
        shutil.copytree(PARTS, self.tmp / "parts")
        self.build("probe", [PARTS / "probe_cases.c"], ["-mbranch-protection=standard", *FLAGS])
        self.assertIn(".note.gnu.property", (self.tmp / "probe").read_text(), "the build no longer marks the probe")
        self.build("attrs", [self.asm("attrs", ATTRS.format(""))], [])
        for name, text in WRONG.items():
            self.build(name, [self.asm(name, text)], [])

    def asm(self, name, text):
        path = self.tmp / f"{name}.s"
        path.write_text(text)
        return path

    def build(self, name, sources, flags):
        obj = self.tmp / f"{name}.o"
        subprocess.run([CC, "--target=aarch64-linux-musl", *flags, "-c", *sources, "-o", obj], check=True)
        header = subprocess.run([READELF, "-h", obj], capture_output=True, text=True, check=True).stdout
        count = next(x.split()[-1] for x in header.splitlines() if "Number of section headers" in x)
        (self.tmp / f"{name}.headers").write_text(count)
        records = subprocess.run([READELF, "--elf-output-style=LLVM", "-S", obj],
                                 capture_output=True, text=True, check=True).stdout
        (self.tmp / name).write_text(records)

    def refused(self, name, arch):
        headers = (self.tmp / f"{name}.headers").read_text()
        return subprocess.run(["bash", "-c", HOLD, "-", arch, self.tmp / "parts", headers, self.tmp / name],
                              capture_output=True, text=True, check=True).stdout.splitlines()

    def each(self):
        return [self.refused(name, arch) for name in ("probe", "attrs", *WRONG) for arch in ("aarch64", "x86_64")]

    def test_the_aarch64_probe_and_attributes_are_taken(self):
        self.assertEqual(self.refused("probe", "aarch64"), [])
        self.assertEqual(self.refused("attrs", "aarch64"), [])

    def test_both_sections_are_refused_on_x86_64(self):
        self.assertIn("unlisted '.note.gnu.property'", self.refused("probe", "x86_64"))
        self.assertIn("unlisted '.ARM.attributes'", self.refused("attrs", "x86_64"))

    def test_each_section_with_flags_not_its_own_is_refused(self):
        for name in WRONG:
            self.assertEqual(self.refused(name, "aarch64"), [f"flags {name}"], name)

    def test_each_planted_revert_is_caught(self):
        held = self.each()
        path = self.tmp / "parts" / "dev.sh"
        text = (PARTS / "dev.sh").read_text()
        for name, (now, before) in PLANTS.items():
            self.assertEqual(text.count(now), 1, now)
            path.write_text(text.replace(now, before))
            try:
                self.assertNotEqual(self.each(), held, f"{name} was not caught")
            finally:
                path.write_text(text)


if __name__ == "__main__":
    unittest.main()
