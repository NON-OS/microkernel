# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The development probe built and checked, over a built C library (adr/0006,
the probe page): NONOS_MUSL, else target/nonos_musl, holding
dev/nonos_dev_probe.o. userland/nonos_musl/dev_probe.sh fails when libc.a
defines a probe name or the object a third symbol. tools/nonos-native-check
takes a program on the probe with --dev and refuses it without; its
`refuses` passes, and fails under each planted revert of the --dev check:
a relocation accepted, a local symbol skipped, the llvm-nm test dropped."""

import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MUSL = Path(os.environ.get("NONOS_MUSL", ROOT / "target/nonos_musl"))
OBJ = MUSL / "dev/nonos_dev_probe.o"
TOOLS = all(shutil.which(t) for t in ("clang", "llvm-nm", "llvm-objdump", "llvm-readelf", "llvm-ar"))
PLANTS = {
    "a relocation accepted": ('[ -z "$found" ] || fail "$obj holds relocations', 'true || fail "$obj holds relocations'),
    "a local symbol skipped": ('"$NM" --defined-only "$obj"', '"$NM" --defined-only --extern-only "$obj"'),
    "the llvm-nm test dropped": ('[ "$found" = "$PROBE_NAMES " ] || fail', 'true || fail'),
}
MAIN = "long nonos_dev_probe_tool_form(void), nonos_dev_probe_local_sign(void);\n" \
       "int main(void) { return (int)(nonos_dev_probe_tool_form() + nonos_dev_probe_local_sign()); }\n"


def run(*args, **kw):
    return subprocess.run([str(a) for a in args], capture_output=True, text=True, **kw)


@unittest.skipUnless(TOOLS and OBJ.is_file(), "a built C library with its probe, and the LLVM tools")
class Built(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp)

    def library(self, extra=""):
        """A copy of the out directory for dev_probe.sh, the probe source
        with `extra` added; the sysroot shared but for libc.a."""
        out = self.tmp / "musl"
        (out / "src/dev").mkdir(parents=True)
        (out / "sysroot/lib").mkdir(parents=True)
        (out / "sysroot/include").symlink_to(MUSL / "sysroot/include")
        shutil.copytree(MUSL / "src/src/nonos", out / "src/src/nonos")
        for f in ("probe.c", "nonos_dev_probe.h"):
            shutil.copy(ROOT / "userland/nonos_musl/overlay/dev" / f, out / "src/dev")
        with open(out / "src/dev/probe.c", "a") as f:
            f.write(extra)
        shutil.copy(MUSL / "sysroot/lib/libc.a", out / "sysroot/lib")
        return out

    def dev_probe(self, out):
        flags = "--target=x86_64-unknown-linux-musl -fPIC -O2 -fstack-protector-strong -fstack-clash-protection -march=x86-64"
        return run("bash", ROOT / "userland/nonos_musl/dev_probe.sh", out, "clang", flags)

    def test_the_probe_is_made_outside_the_sysroot(self):
        out = self.library()
        r = self.dev_probe(out)
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertTrue((out / "dev/nonos_dev_probe.o").is_file())
        self.assertEqual(sorted(p.name for p in (out / "sysroot/lib").iterdir()), ["libc.a"])

    def test_a_probe_name_in_libc_a_fails_the_build(self):
        out = self.library()
        self.assertEqual(self.dev_probe(out).returncode, 0)
        run("llvm-ar", "r", out / "sysroot/lib/libc.a", out / "dev/nonos_dev_probe.o", check=True)
        r = self.dev_probe(out)
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("libc.a defines a name of the development probe", r.stderr)

    def test_a_third_global_fails_the_build(self):
        r = self.dev_probe(self.library("long nonos_dev_probe_third(void) { return 3; }\n"))
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("it defines: nonos_dev_probe_local_sign nonos_dev_probe_third", r.stderr)

    def program(self):
        (self.tmp / "main.c").write_text(MAIN)
        exe = self.tmp / "probe.elf"
        run(MUSL / "nonos-cc", self.tmp / "main.c", OBJ, "-o", exe, check=True)
        return exe

    def test_the_probe_is_taken_with_dev_and_refused_without(self):
        exe, check = self.program(), ROOT / "tools/nonos-native-check"
        r = run("bash", check, "program", "x86_64", exe, MUSL, "--dev")
        self.assertEqual(r.returncode, 0, r.stderr)
        r = run("bash", check, "program", "x86_64", exe, MUSL)
        self.assertNotEqual(r.returncode, 0)
        self.assertRegex(r.stderr, "itself.* nonos_dev_probe_local_sign nonos_dev_probe_tool_form")

    def refuses(self, plant=None):
        tools = self.tmp / "tools"
        shutil.copytree(ROOT / "tools/nonos_native_check", tools / "nonos_native_check")
        shutil.copy(ROOT / "tools/nonos-native-check", tools)
        if plant:
            dev = tools / "nonos_native_check/dev.sh"
            text = dev.read_text()
            self.assertEqual(text.count(plant[0]), 1, plant[0])
            dev.write_text(text.replace(*plant))
        return run("bash", tools / "nonos-native-check", "refuses", "x86_64", MUSL)

    def test_refuses_holds_and_each_planted_revert_is_caught(self):
        r = self.refuses()
        self.assertEqual(r.returncode, 0, r.stderr)
        for what, plant in PLANTS.items():
            shutil.rmtree(self.tmp / "tools")
            self.assertNotEqual(self.refuses(plant).returncode, 0, f"{what} was not caught")


if __name__ == "__main__":
    unittest.main()
