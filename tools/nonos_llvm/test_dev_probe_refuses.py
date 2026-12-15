# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The --dev check of tools/nonos-native-check (nonos_native_check/dev.sh)
over a built C library, as test_dev_probe_build.py finds it. The flags
dev_probe.sh builds the probe with are each held: without
-fno-stack-protector or -ffunction-sections the object is refused. A local
symbol fails the build. `refuses` passes, and fails under each planted
revert of the --dev check."""

import os
import shutil
import unittest

from nonos_llvm.test_dev_probe_build import BUILT, MUSL, ROOT, Probe, run

DEV = "nonos_native_check/dev.sh"
REFUSES = "nonos_native_check/refuses_dev.sh"
# name: (file, text as it is, text of the revert)
PLANTS = {
    "a relocation accepted": (DEV, '[ -z "$found" ] && grep -qx "There are no relocations in this file." "$work',
                              'true || grep -qx "There are no relocations in this file." "$work'),
    "relocations read in the code alone": (DEV, '[ -z "$found" ] && grep -qx "There are no relocations in this file."'
                                           ' "$work/probe.relocations" ||',
                                           '! grep -q "rela[.]text" "$work/probe.relocations" ||'),
    "a section outside the list taken": (DEV, '[ -z "$found" ] || fail "$obj holds sections a',
                                         'true || fail "$obj holds sections a'),
    "--dev on any program": (DEV, 'case "$file" in */bin/cc-test) ;;', 'case "$file" in *) ;;'),
    "section flags not read": (DEV, '[ -z "$found" ] || fail "$obj holds sections of the wrong flags',
                               'true || fail "$obj holds sections of the wrong flags'),
    "sections read by column": (DEV, 'awk -v headers="$found" -f "$PARTS/sections.awk" "$work/probe.records"',
                                "sed -n 's/^ *\\[ *[1-9][0-9]*\\] //p' \"$work/probe.sections\" |"
                                " awk '{print (NF == 10 ? $7 : \"-\"), $1}'"),
    "a name read with its spaces trimmed": (DEV, "while IFS= read -r line; do\n\t\tlisted",
                                            "while read -r line; do\n\t\tlisted"),
    "a name found in the text of the list": (DEV, 'for word in $SECTIONS; do [ "$word" = "$1" ] && return 0; done',
                                             'case "$SECTIONS" in *" $1 "*) return 0 ;; esac'),
    "a written text section taken": (DEV, '.text | .text.*) [ "$flags" = AX ]', '.text | .text.*) true'),
    "a local symbol skipped": (DEV, '"$NM" --defined-only "$obj"', '"$NM" --defined-only --extern-only "$obj"'),
    "the llvm-nm test dropped": (DEV, '[ "$found" = "$PROBE_NAMES " ] || fail', 'true || fail'),
    "the trap scan dropped": (DEV, '[ "$found" = "own nonos_dev_probe_local_sign own nonos_dev_probe_tool_form " ] ||',
                              'true ||'),
    "the machine not read": (DEV, 'grep -q "Machine:.*$machine" "$work/probe.header" ||', 'true ||'),
    "a section shared": (DEV, 'grep -q " \\.text\\.$found " "$work/probe.sections" ||', 'true ||'),
    "a name with a line break read": ("nonos_native_check/names.sh", '[ "$status" = 1 ] ||',
                                      "true ||"),
    "any third word taken as --dev": ("nonos-native-check", "2:|3:--dev) ;;", "2:|3:*) ;;"),
    "the cases built without sections": (REFUSES, "-fno-stack-protector -ffunction-sections -ffreestanding -Wno",
                                         "-fno-stack-protector -ffreestanding -Wno"),
    "the cases built with the guard": (REFUSES, "-fno-stack-protector -ffunction-sections -ffreestanding -Wno",
                                       "-ffunction-sections -ffreestanding -Wno"),
}


@unittest.skipUnless(BUILT, "a built C library with its probe, and the LLVM tools")
class Refuses(Probe, unittest.TestCase):
    def test_each_flag_of_the_probe_is_held_by_dev(self):
        """dev_probe.sh as it is, then with each flag dropped: the object
        is taken, then refused for the relocation of the stack guard, for
        its one section or for the relocations of its unwind tables
        (-ffreestanding leaves none). `refuses` is the other test."""
        flags = "$CFLAGS -fno-stack-protector -ffunction-sections "
        for plant, refusal in ((None, None), ((flags, "$CFLAGS -ffunction-sections "), "holds relocations"),
                               ((flags, "$CFLAGS -fno-stack-protector "), "no section of its own"),
                               (("-std=c99 -ffreestanding ", "-std=c99 "), "holds relocations, each one an"
                                " instruction or a word the check cannot hold: '.rela.eh_frame'")):
            shutil.rmtree(self.tmp / "musl", ignore_errors=True)
            out = self.library()
            self.assertEqual(self.dev_probe(out, plant).returncode, 0)
            shutil.rmtree(out / "sysroot")
            (out / "sysroot").symlink_to(MUSL / "sysroot")
            exe = self.program(out / "dev/nonos_dev_probe.o")
            r = run("bash", ROOT / "tools/nonos-native-check", "program", "x86_64", exe, out, "--dev",
                    env={**os.environ, "NONOS_NATIVE_PROVED": "1"})
            if refusal is None:
                self.assertEqual(r.returncode, 0, r.stderr)
            else:
                self.assertNotEqual(r.returncode, 0, plant)
                self.assertIn(refusal, r.stderr)

    def test_a_local_symbol_fails_the_build_and_extern_only_misses_it(self):
        """dev_probe.sh counts every defined symbol, a local one too; with
        --extern-only, the planted revert, the same probe is built."""
        local = 'static __attribute__((used)) const char x[] = "x";\n'
        r = self.dev_probe(self.library(local))
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("nonos_dev_probe_tool_form x", r.stderr)
        shutil.rmtree(self.tmp / "musl")
        plant = ('"$NM" --defined-only "$OUT/dev', '"$NM" --defined-only --extern-only "$OUT/dev')
        self.assertEqual(self.dev_probe(self.library(local), plant).returncode, 0)

    def refuses(self, plant=None):
        tools = self.tmp / "tools"
        shutil.rmtree(tools, ignore_errors=True)
        shutil.copytree(ROOT / "tools/nonos_native_check", tools / "nonos_native_check")
        shutil.copy(ROOT / "tools/nonos-native-check", tools)
        if plant:
            path, now, before = plant
            text = (tools / path).read_text()
            self.assertEqual(text.count(now), 1, now)
            (tools / path).write_text(text.replace(now, before))
        return run("bash", tools / "nonos-native-check", "refuses", "x86_64", MUSL)

    def test_refuses_holds_and_each_planted_revert_is_caught(self):
        r = self.refuses()
        self.assertEqual(r.returncode, 0, r.stderr)
        for what, plant in PLANTS.items():
            self.assertNotEqual(self.refuses(plant).returncode, 0, f"{what} was not caught")


if __name__ == "__main__":
    unittest.main()
