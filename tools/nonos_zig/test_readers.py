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
"""The Zig checks of NONOS objects and programs (nonos-zig as
userland/nonos_zig/build.sh writes it, and std/check-built.sh) read ELF
with the LLVM tools of the build inputs, so they hold on a Mac, whose
objdump, readelf and nm read only its own format. The fixture of
nonos_lua.test_readers makes the objects, programs and refusing tools."""

import os
import re
import subprocess
import tempfile
import unittest

from nonos_lua.test_readers import MISSING, ROOT, Fixture

ZIG = os.path.join(ROOT, "userland", "nonos_zig")


def written_nonos_zig(fx, emitted):
    """nonos-zig as build.sh writes it for x86_64, with a zig that emits
    the object `emitted` and a C compiler that only says it linked."""
    with open(os.path.join(ZIG, "build.sh")) as f:
        build = f.read()
    case = re.search(r'^case "\$ARCH" in\n.*?^esac\n', build, re.M | re.S).group(0)
    write = re.search(r'^sed -e "s\|@BASH@.*?> "\$OUT/nonos-zig"\n', build, re.M | re.S).group(0)
    out = os.path.join(fx.root, "zig-" + os.path.basename(emitted))
    os.makedirs(out, exist_ok=True)
    zig = os.path.join(out, "zig")
    with open(zig, "w") as f:
        f.write(f'#!/bin/sh\nfor a; do case "$a" in -femit-bin=*) cp "{emitted}" "${{a#-femit-bin=}}" ;; esac; done\n')
    cc = os.path.join(out, "cc")
    with open(cc, "w") as f:
        f.write('#!/bin/sh\necho linked "$@"\n')
    os.chmod(zig, 0o755)
    os.chmod(cc, 0o755)
    script = f'set -euo pipefail\nARCH=x86_64\n{case}{write}'
    env = dict(fx.env, HERE=ZIG, OUT=out, ZIG=zig, MUSL=out)
    os.rename(cc, os.path.join(out, "nonos-cc"))
    subprocess.run(["bash", "-c", script], check=True, env=env)
    return os.path.join(out, "nonos-zig")


@unittest.skipIf(MISSING, f"needs {', '.join(MISSING)} on PATH")
class ZigReaders(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.dir = tempfile.TemporaryDirectory()
        cls.fx = Fixture(cls.dir.name)

    @classmethod
    def tearDownClass(cls):
        cls.dir.cleanup()

    def compile(self, name):
        nonos_zig = written_nonos_zig(self.fx, self.fx.obj(name))
        out = os.path.join(self.fx.root, name + ".prog")
        p = subprocess.run(["bash", nonos_zig, "p.zig", "-o", out], capture_output=True, text=True, env=self.fx.env)
        return p.returncode, p.stdout + p.stderr

    def test_nonos_zig_links_a_clean_object(self):
        code, out = self.compile("clean")
        self.assertEqual(code, 0, out)
        self.assertTrue(out.startswith("linked "), out)

    def test_nonos_zig_refuses_an_object_that_traps(self):
        code, out = self.compile("trap")
        self.assertEqual(code, 1, out)
        self.assertIn("traps into the kernel itself in: <main>:", out)

    def test_check_built_reads_the_program_with_llvm(self):
        script = os.path.join(ZIG, "std", "check-built.sh")
        code, out = self.fx.check(script, self.fx.program("clean"), self.fx.sysroot)
        self.assertEqual(code, 0, out)
        self.assertIn("is a static PIE, 1 functions trap, all in the C library", out)
        code, out = self.fx.check(script, self.fx.program("trap"), self.fx.sysroot)
        self.assertEqual(code, 1, out)
        self.assertIn("traps outside the NONOS C library: main", out)


if __name__ == "__main__":
    unittest.main()
