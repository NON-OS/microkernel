# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The development probe built and checked, over a built C library (adr/0006,
the probe page): NONOS_MUSL, else target/nonos_musl, holding the probe.
userland/nonos_musl/dev_probe.sh fails when libc.a defines a probe name or
the object a third symbol. The sysroot holds no probe, by name or by symbol.
nonos-native-check takes a program on the probe with --dev, refuses it
without. Flags, `refuses`, planted reverts: test_dev_probe_refuses.py."""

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
BUILT = TOOLS and OBJ.is_file()
MAIN = "long nonos_dev_probe_tool_form(void), nonos_dev_probe_local_sign(void);\n" \
       "int main(void) { return (int)(nonos_dev_probe_tool_form() + nonos_dev_probe_local_sign()); }\n"


def run(*args, **kw):
    return subprocess.run([str(a) for a in args], capture_output=True, text=True, **kw)


def sysroot_problems(sysroot):
    """Each file of `sysroot` that is the probe by name, or an object or
    archive that defines a probe name."""
    out = []
    for path in sorted(p for p in Path(sysroot).rglob("*") if p.is_file()):
        if "nonos_dev_probe" in path.name:
            out.append(f"{path} is the probe")
        elif path.suffix in (".a", ".o") and "nonos_dev_probe_" in run("llvm-nm", "--defined-only", path).stdout:
            out.append(f"{path} defines a probe name")
    return out


class Probe:
    """A scratch directory, a copy of the library for dev_probe.sh and a
    program on a probe object, named bin/cc-test as --dev asks."""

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

    def dev_probe(self, out, plant=None):
        flags = "--target=x86_64-unknown-linux-musl -fPIC -O2 -fstack-protector-strong -fstack-clash-protection -march=x86-64"
        script = ROOT / "userland/nonos_musl/dev_probe.sh"
        if plant:
            text = script.read_text()
            self.assertEqual(text.count(plant[0]), 1, plant[0])
            script = self.tmp / "dev_probe.sh"
            script.write_text(text.replace(*plant))
        return run("bash", script, out, "clang", flags)

    def program(self, obj=OBJ):
        (self.tmp / "main.c").write_text(MAIN)
        exe = self.tmp / "bin/cc-test"
        exe.parent.mkdir(exist_ok=True)
        run(MUSL / "nonos-cc", self.tmp / "main.c", obj, "-o", exe, check=True)
        return exe


@unittest.skipUnless(BUILT, "a built C library with its probe, and the LLVM tools")
class Built(Probe, unittest.TestCase):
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

    def test_the_sysroot_holds_no_probe(self):
        self.assertEqual(sysroot_problems(MUSL / "sysroot"), [])
        copy = self.tmp / "sysroot"
        shutil.copytree(MUSL / "sysroot", copy, symlinks=True)
        shutil.copy(OBJ, copy / "lib/dev.o")
        self.assertEqual(sysroot_problems(copy), [f"{copy}/lib/dev.o defines a probe name"])
        shutil.copy(MUSL / "dev/nonos_dev_probe.h", copy / "include")
        self.assertIn(f"{copy}/include/nonos_dev_probe.h is the probe", sysroot_problems(copy))

    def test_the_probe_is_taken_with_dev_and_refused_without(self):
        exe, check = self.program(), ROOT / "tools/nonos-native-check"
        r = run("bash", check, "program", "x86_64", exe, MUSL, "--dev")
        self.assertEqual(r.returncode, 0, r.stderr)
        r = run("bash", check, "program", "x86_64", exe, MUSL)
        self.assertNotEqual(r.returncode, 0)
        self.assertRegex(r.stderr, "itself.* nonos_dev_probe_local_sign nonos_dev_probe_tool_form")


if __name__ == "__main__":
    unittest.main()
