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
"""The choice of guest program in build.py: static where the static build
works, else the host build with the libraries `ldd` names, and the fact
recorded beside the result says which it was. The build and ldd are
stubbed, so no compiler or guest is needed.

    python3 -m unittest benchmarks/kernel-latency/test_build.py"""

import os
import subprocess
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import build  # noqa: E402

LDD = "\tlibc.so.6 => /lib/libc.so.6 (0x1)\n\t/lib64/ld-linux-x86-64.so.2 (0x2)\n"


class GuestProgram(unittest.TestCase):
    def setUp(self):
        self.saved = build.program, build.sh, build.initramfs.interpreter

    def tearDown(self):
        build.program, build.sh, build.initramfs.interpreter = self.saved

    def test_static_build_carries_no_libraries(self):
        build.program = lambda static: "/out/static" if static else "/out/host"
        facts = {}
        self.assertEqual(build.guest_program(facts), ("/out/static", []))
        self.assertEqual(facts["linux guest program"], "static")

    def test_failed_static_build_falls_back_with_its_libraries(self):
        def program(static):
            if static:
                raise subprocess.CalledProcessError(101, "cargo")
            return "/out/host"
        build.program = program
        build.sh = lambda *argv, **kw: LDD if argv[0] == "ldd" else ""
        # The program names its loader in a store, not where ldd says.
        build.initramfs.interpreter = lambda p: "/store/glibc/lib/ld-linux-x86-64.so.2"
        facts = {}
        prog, libs = build.guest_program(facts)
        self.assertEqual(prog, "/out/host")
        self.assertEqual(libs, ["/lib/libc.so.6", "/lib64/ld-linux-x86-64.so.2",
                                "/store/glibc/lib/ld-linux-x86-64.so.2"])
        self.assertEqual(facts["linux guest program"], "dynamic, loader and 3 libraries in the initramfs")


if __name__ == "__main__":
    unittest.main()
