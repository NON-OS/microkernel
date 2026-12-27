# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""The Lua checks of NONOS objects and programs (userland/nonos_lua
check-object.sh and check-built.sh) read ELF with the LLVM tools of the
build inputs, so they hold on a build machine whose objdump, readelf and nm
read only its own format, a Mac. Here those three refuse every file, and
the checks still keep a clean object and program and refuse one that traps
by itself. Built with clang and ld.lld for x86_64."""

import os
import shutil
import subprocess
import tempfile
import unittest

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
LUA = os.path.join(ROOT, "userland", "nonos_lua")
NEEDED = ("clang", "ld.lld", "llvm-ar", "llvm-objdump", "llvm-readelf", "llvm-nm", "file")
MISSING = [t for t in NEEDED if shutil.which(t) is None]

SYSCALL = '__asm__ volatile("syscall" : "=a"(r) : "a"(n) : "rcx", "r11", "memory");'
SOURCES = {
    "libc.c": "long sys(long n) { long r; " + SYSCALL + " return r; }\n",
    "crt1.c": "int main(void); long sys(long); void _start(void) { sys(60 + main()); for (;;) ; }\n",
    "crti.c": "",
    "crtn.c": "",
    "clean.c": "long sys(long); int main(void) { return (int)sys(39); }\n",
    "trap.c": "int main(void) { long r, n = 39; " + SYSCALL + " return (int)r; }\n",
}


class Fixture:
    """Objects, a sysroot whose libc.a and start files hold the one trap,
    programs built from them, and a bin directory of an objdump, a readelf
    and an nm that refuse every file, as those of a Mac refuse ELF."""

    def __init__(self, root):
        self.root = root
        self.sysroot = os.path.join(root, "sysroot")
        lib = os.path.join(self.sysroot, "lib")
        os.makedirs(lib)
        for name, text in SOURCES.items():
            src = os.path.join(root, name)
            with open(src, "w") as f:
                f.write(text)
            out = os.path.join(lib if name.startswith("crt") else root, name[:-2] + ".o")
            self.run("clang", "--target=x86_64-linux-musl", "-ffreestanding", "-fPIE", "-O1", "-c", src, "-o", out)
        self.run("llvm-ar", "rcs", os.path.join(lib, "libc.a"), self.obj("libc"))
        self.fake = os.path.join(root, "gnu")
        os.makedirs(self.fake)
        for tool in ("objdump", "readelf", "nm"):
            path = os.path.join(self.fake, tool)
            with open(path, "w") as f:
                f.write(f'#!/bin/sh\necho "{tool}: file format not recognized" >&2\nexit 1\n')
            os.chmod(path, 0o755)
        self.env = dict(os.environ, PATH=self.fake + os.pathsep + os.environ["PATH"])

    def run(self, *argv, env=None):
        return subprocess.run(argv, check=True, capture_output=True, text=True, env=env)

    def obj(self, name):
        return os.path.join(self.root, name + ".o")

    def program(self, name, mode="pie"):
        """A static PIE, a static executable at a fixed address (exec), a
        shared library (shared), a PIE that names a loader (loader), or one
        that needs a shared library (needs), of crt1.o, the object and libc.a."""
        out = os.path.join(self.root, f"{name}.{mode}")
        lib = os.path.join(self.sysroot, "lib")
        flags = {"pie": ["-static", "-pie", "--no-dynamic-linker"], "exec": ["-static"], "shared": ["-shared"],
                 "loader": ["-pie", "--dynamic-linker=/lib/ld-musl-x86_64.so.1"],
                 "needs": ["-pie", "--no-dynamic-linker", self.shared_libc()]}[mode]
        self.run("ld.lld", *flags, os.path.join(lib, "crt1.o"), self.obj(name),
                 os.path.join(lib, "libc.a"), "-o", out)
        return out

    def shared_libc(self):
        out = os.path.join(self.root, "libc.so")
        if not os.path.exists(out):
            self.run("ld.lld", "-shared", "-soname", "libc.so", self.obj("libc"), "-o", out)
        return out

    def check(self, script, *args):
        """(exit status, stdout and stderr) of a check under the refusing tools."""
        p = subprocess.run(["bash", script, *args], capture_output=True, text=True, env=self.env)
        return p.returncode, p.stdout + p.stderr


@unittest.skipIf(MISSING, f"needs {', '.join(MISSING)} on PATH")
class LuaReaders(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.dir = tempfile.TemporaryDirectory()
        cls.fx = Fixture(cls.dir.name)

    @classmethod
    def tearDownClass(cls):
        cls.dir.cleanup()

    def test_the_stand_ins_refuse_elf(self):
        p = subprocess.run(["objdump", "-d", self.fx.obj("clean")], capture_output=True, text=True, env=self.fx.env)
        self.assertNotEqual(p.returncode, 0)
        self.assertIn("file format not recognized", p.stderr)

    def test_an_object_is_read_with_llvm(self):
        script = os.path.join(LUA, "check-object.sh")
        self.assertEqual(self.fx.check(script, "x86_64", self.fx.obj("clean")), (0, ""))
        code, out = self.fx.check(script, "x86_64", self.fx.obj("trap"))
        self.assertEqual(code, 1, out)
        self.assertIn("traps into the kernel itself in: main", out)

    def test_a_program_is_read_with_llvm(self):
        script = os.path.join(LUA, "check-built.sh")
        code, out = self.fx.check(script, self.fx.program("clean"), self.fx.sysroot, "x86_64")
        self.assertEqual(code, 0, out)
        self.assertIn("is a static PIE for x86_64, 1 functions trap, all in the C library", out)
        code, out = self.fx.check(script, self.fx.program("trap"), self.fx.sysroot, "x86_64")
        self.assertEqual(code, 1, out)
        self.assertIn("traps outside the NONOS C library: main", out)

    def test_a_program_that_is_not_a_pie_is_refused(self):
        script = os.path.join(LUA, "check-built.sh")
        for mode in ("exec", "shared"):
            code, out = self.fx.check(script, self.fx.program("clean", mode), self.fx.sysroot, "x86_64")
            self.assertEqual(code, 1, f"{mode}: {out}")
            self.assertIn("not a PIE", out)

    def test_a_program_that_names_a_loader_or_a_library_is_refused(self):
        script = os.path.join(LUA, "check-built.sh")
        for mode, why in (("loader", "names a loader"), ("needs", "needs a shared library")):
            code, out = self.fx.check(script, self.fx.program("clean", mode), self.fx.sysroot, "x86_64")
            self.assertEqual(code, 1, f"{mode}: {out}")
            self.assertIn(why, out)


if __name__ == "__main__":
    unittest.main()
