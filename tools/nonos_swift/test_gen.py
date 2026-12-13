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
"""gen.py: the table of the program holds each run line with its entry
point and directives, every byte of its strings written so C reads it back
as the same UTF-8, the skips with their reasons, and a compile line for
each run line with the flags of its build."""

import os
import re
import shutil
import subprocess
import tempfile
import unittest

from nonos_swift import gen, select
from nonos_swift.fake_tree import tree

SUITE = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))),
                     "userland", "nonos_swift", "suite")


class Gen(unittest.TestCase):
    def test_c_string(self):
        self.assertEqual(gen.c_string('a"b\\c?\nü'), '"a\\042b\\134c\\077\\012\\303\\274"')

    def test_the_table_and_the_compile_list(self):
        with tempfile.TemporaryDirectory() as d:
            t = tree(os.path.join(d, "tree"))
            out = os.path.join(d, "out")
            os.makedirs(out)
            self.assertEqual(gen.write(t, select.text(t), out), (6, 6))
            with open(os.path.join(out, "cases.c"), encoding="ascii") as f:
                c = f.read()
            with open(os.path.join(out, "compile.txt"), encoding="utf-8") as f:
                compile_lines = f.read().splitlines()
            self.assertIn('{ "a-simple.swift", swift_case_0, "C one\\012N two\\012" },', c)
            self.assertIn('swift_case_3, "C Gr\\303\\274\\303\\237e \\042q\\042\\012" }', c)
            self.assertIn("const int swift_n_cases = 6;", c)
            self.assertIn("const int swift_n_skips = 6;", c)
            self.assertEqual(len(re.findall(r"^int swift_case_\d+\(int, char \*\*\);$", c, re.M)), 6)
            self.assertEqual(compile_lines[2], "2\tj-ir.swift\t-enable-experimental-feature Embedded -O")
            self.assertEqual(compile_lines[5], "5\tl-twice.swift\t-enable-experimental-feature Embedded -Osize -g")
            self.assertIn('{ "l-twice.swift#2", swift_case_5, "C a\\012" },', c)
            self.assertEqual(len(compile_lines), 6)
            with self.assertRaises(SystemExit):
                gen.write(t, select.text(t).replace("run k-unicode", "skip k-unicode x"), out)

    @unittest.skipUnless(shutil.which("cc"), "no C compiler")
    def test_the_table_compiles_and_reads_back(self):
        with tempfile.TemporaryDirectory() as d:
            t = tree(os.path.join(d, "tree"))
            gen.write(t, select.text(t), d)
            main = os.path.join(d, "main.c")
            with open(main, "w") as f:
                f.write('#include <stdio.h>\n#include "cases.h"\n'
                        + "".join(f"int swift_case_{i}(int c, char **v) {{ (void)c; (void)v; return 0; }}\n"
                                  for i in range(6))
                        + "int main(void) { fputs(swift_cases[3].checks, stdout);"
                        + ' printf("%s|%d\\n", swift_skips[0].why, swift_n_skips); return 0; }\n')
            exe = os.path.join(d, "t")
            subprocess.run(["cc", "-std=c99", "-Wall", "-Werror", "-I", SUITE, "-I", d, "-o", exe, main,
                            os.path.join(d, "cases.c")], check=True)
            got = subprocess.run([exe], check=True, capture_output=True).stdout.decode("utf-8")
        self.assertEqual(got, 'C Grüße "q"\nit requires OS=macosx, which the build does not meet|6\n')


if __name__ == "__main__":
    unittest.main()
