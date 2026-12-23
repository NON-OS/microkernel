# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The start file of a build script in the carried toolchain
(startfile.py, userland/nonos_rustc/carry.sh): a static PIE linked as
rustc links one, with rcrt1.o, fails on the start state libc.a reads
until crt1.o of the C library takes the place of rcrt1.o."""

import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

from . import startfile

ROOT = Path(__file__).resolve().parents[2]
SOURCES = {
    "crt1.c": 'char __nonos_start_cwd[256] __attribute__((visibility("hidden")));\n'
              "int main(void);\nvoid _start(void) { main(); }\n",
    "rcrt1.c": "int main(void);\nvoid __dls2(void) { main(); }\nvoid _start(void) { __dls2(); }\n",
    "bare.c": "int main(void);\nvoid _start(void) { main(); }\n",
    "fd.c": 'extern char __nonos_start_cwd[] __attribute__((visibility("hidden")));\n'
            "int __nonos_pid;\nchar *cwd(void) { return __nonos_start_cwd + __nonos_pid; }\n",
    "main.c": "char *cwd(void);\nint main(void) { return cwd()[0]; }\n",
}


class StartFile(unittest.TestCase):
    def setUp(self):
        if not all(shutil.which(t) for t in ("clang", "llvm-ar", "llvm-nm", "ld.lld")):
            self.skipTest("clang, llvm-ar, llvm-nm and ld.lld are needed")
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp)
        self.lib, self.sc = self.tmp / "lib", self.tmp / "self-contained"
        self.lib.mkdir()
        self.sc.mkdir()
        for name, text in SOURCES.items():
            (self.tmp / name).write_text(text)
            subprocess.run(["clang", "--target=x86_64-unknown-linux-musl", "-fPIC", "-O1", "-c",
                            str(self.tmp / name), "-o", str(self.tmp / name.replace(".c", ".o"))], check=True)
        subprocess.run(["llvm-ar", "rcs", str(self.lib / "libc.a"), str(self.tmp / "fd.o")], check=True)
        shutil.copy(self.tmp / "crt1.o", self.lib / "crt1.o")
        shutil.copy(self.tmp / "rcrt1.o", self.sc / "rcrt1.o")

    def link(self):
        return subprocess.run(["ld.lld", "-static", "-pie", "--no-dynamic-linker", "-o", str(self.tmp / "out"),
                               str(self.sc / "rcrt1.o"), str(self.tmp / "main.o"), str(self.lib / "libc.a")],
                              capture_output=True, text=True)

    def test_the_rcrt1_of_the_c_library_fails_the_link(self):
        failed = self.link()
        self.assertNotEqual(failed.returncode, 0)
        self.assertIn("undefined hidden symbol: __nonos_start_cwd", failed.stderr)
        self.assertEqual(startfile.needed(self.lib / "libc.a"), {"__nonos_start_cwd"})

    def test_crt1_takes_the_place_of_rcrt1_and_the_link_holds(self):
        self.assertEqual(startfile.place(self.sc, self.lib), self.sc / "rcrt1.o")
        self.assertEqual((self.sc / "rcrt1.o").read_bytes(), (self.lib / "crt1.o").read_bytes())
        linked = self.link()
        self.assertEqual(linked.returncode, 0, linked.stderr)

    def test_a_start_file_lacking_the_start_state_is_refused(self):
        shutil.copy(self.tmp / "bare.o", self.lib / "crt1.o")
        with self.assertRaises(SystemExit) as e:
            startfile.place(self.sc, self.lib)
        self.assertIn("__nonos_start_cwd", str(e.exception))


class Carry(unittest.TestCase):
    def test_carry_puts_the_start_file_in_the_carried_sysroot(self):
        carry = (ROOT / "userland/nonos_rustc/carry.sh").read_text()
        call = 'py nonos_rustc start "$OUT/lib/rustlib/$HOST/lib/self-contained" "$MUSL/sysroot/lib"'
        self.assertEqual(carry.count(call), 1)
        self.assertLess(carry.index('cp -R "$ALL/lib/rustlib/$HOST/lib" "$OUT/lib/rustlib/$HOST/lib"'),
                        carry.index(call))


if __name__ == "__main__":
    unittest.main()
