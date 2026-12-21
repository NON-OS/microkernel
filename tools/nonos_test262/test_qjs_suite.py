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
"""qjs_suite.c, the main of the test262 runner, built on this host over a
small tree with run-test262 replaced by a stand-in that prints what it
was handed: `qjs` writes the tree, nested paths too, rewrites a changed
file and leaves an unchanged one, sets PATH only where none is given, and
hands on its arguments; any other command line passes untouched; too many
arguments, too long a root or one it cannot write is refused."""

import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

from nonos_test262 import embed
from nonos_test262.test_embed import HERE, tree

STAND_IN = r"""#include <stdio.h>
#include <stdlib.h>
#include <unistd.h>
int run262_main(int argc, char **argv)
{
	char cwd[512];
	const char *path = getenv("PATH");
	printf("cwd %s\npath %s\n", getcwd(cwd, sizeof cwd) ? cwd : "?", path ? path : "(none)");
	for (int i = 0; i < argc; i++) printf("arg %s\n", argv[i]);
	return argv[argc] ? 9 : 0;
}
"""


@unittest.skipUnless(shutil.which("clang"), "needs clang")
class Wrapper(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.work = Path(tempfile.mkdtemp())
        tree(cls.work / "suite")
        (cls.work / "data.c").write_text(embed.table(cls.work / "suite"))
        (cls.work / "stand_in.c").write_text(STAND_IN)
        cls.program = cls.work / "test262"
        subprocess.run(["clang", "-O1", "-Wall", "-Wextra", "-Werror", "-I", str(HERE), "-o", str(cls.program),
                        str(HERE / "qjs_suite.c"), str(cls.work / "data.c"), str(cls.work / "stand_in.c")],
                       check=True)

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.work)

    def run_it(self, *args, **env):
        r = subprocess.run([str(self.program), *args], env=env, capture_output=True, text=True)
        return r.returncode, r.stdout.splitlines(), r.stderr

    def test_qjs_writes_the_suite_and_runs_its_config_there(self):
        with tempfile.TemporaryDirectory() as root:
            code, out, _ = self.run_it("qjs", "0", "5", QJS_SUITE_ROOT=root)
            work = Path(root) / "qjs-suite"
            self.assertEqual(code, 0)
            self.assertEqual(out, [f"cwd {os.path.realpath(work)}", "path /capsules", f"arg {self.program}",
                                   "arg -c", "arg tests.conf", "arg 0", "arg 5"])
            self.assertEqual((work / "test/sub/b.js").read_text(), "2;\n")
            (work / "test/a.js").write_text("9;\n")
            os.utime(work / "test/sub/b.js", (1, 1))
            self.run_it("qjs", QJS_SUITE_ROOT=root, PATH="/given")
            self.assertEqual((work / "test/a.js").read_text(), "1;\n", "a file changed, its size kept, is written again")
            self.assertEqual((work / "test/sub/b.js").stat().st_mtime, 1, "an unchanged file is left alone")

    def test_a_given_path_is_kept(self):
        with tempfile.TemporaryDirectory() as root:
            self.assertIn("path /given", self.run_it("qjs", QJS_SUITE_ROOT=root, PATH="/given")[1])

    def test_any_other_command_line_is_run_test262_unchanged(self):
        code, out, _ = self.run_it("-h", PATH="/given")
        self.assertEqual(code, 0)
        self.assertEqual(out[1:], ["path /given", f"arg {self.program}", "arg -h"])
        self.assertNotIn("qjs-suite", out[0])

    def test_too_many_arguments_or_too_long_a_root_is_refused(self):
        with tempfile.TemporaryDirectory() as root:
            code, out, err = self.run_it("qjs", *["-v"] * 17, QJS_SUITE_ROOT=root)
            self.assertEqual((code, out, err), (2, [], "test262 qjs: 17 arguments, at most 16\n"))
            self.assertEqual(self.run_it("qjs", *["-v"] * 16, QJS_SUITE_ROOT=root)[0], 0)
        code, out, err = self.run_it("qjs", QJS_SUITE_ROOT="/" + "r" * 120)
        self.assertEqual((code, out), (2, []))
        self.assertIn("QJS_SUITE_ROOT too long", err)

    def test_a_root_it_cannot_write_is_said(self):
        code, out, err = self.run_it("qjs", QJS_SUITE_ROOT="/proc/none")
        self.assertEqual((code, out), (2, []))
        self.assertIn("could not write the suite under /proc/none/qjs-suite", err)


if __name__ == "__main__":
    unittest.main()
