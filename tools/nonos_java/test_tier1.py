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
"""tier1.py: a test is kept only when one VM can run it by calling main, in
a tier 1 directory, and the list in the tree is the one the pinned release
gives (its header names the release and the count of runs)."""

import io
import os
import tarfile
import tempfile
import unittest

from nonos_java import pins, tier1

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
LIST = os.path.join(ROOT, "userland", "nonos_java", "test", "jtreg-tier1.txt")


def test(run, extra=""):
    return f"/*\n * @test\n{extra} * @run {run}\n */\npublic class T {{}}\n"


class Runs(unittest.TestCase):
    def test_main_is_kept(self):
        self.assertEqual(tier1.runs(test("main T a b")), [["T", "a", "b"]])

    def test_two_runs(self):
        text = test("main T two", " * @run main T one\n")
        self.assertEqual(tier1.runs(text), [["T", "one"], ["T", "two"]])

    def test_other_modes_are_refused(self):
        for run in ("main/othervm T", "junit T", "testng T", "shell t.sh", "driver T", "main/timeout=9 T"):
            self.assertIsNone(tier1.runs(test(run)), run)

    def test_a_vm_option_is_refused(self):
        self.assertIsNone(tier1.runs(test("main -Xmx1g T")))

    def test_a_class_patched_into_a_module_is_refused(self):
        self.assertIsNone(tier1.runs(test("main T", " * @run main java.base/java.lang.P\n")))

    def test_what_one_vm_cannot_give_is_refused(self):
        for extra in (" * @library /test/lib\n", " * @requires os.family == \"linux\"\n",
                      " * @modules java.base/jdk.internal.misc\n", " * @build Helper\n"):
            self.assertIsNone(tier1.runs(test("main T", extra)), extra)
        for body in ("new ProcessBuilder(\"x\")", "System.loadLibrary(\"x\")", "ProcessTools.run()"):
            self.assertIsNone(tier1.runs(test("main T") + body), body)

    def test_what_names_the_compilers_is_refused(self):
        for body in ("// -XX:TieredStopAtLevel=1", "// -Xcomp", "WhiteBox.getWhiteBox()",
                     "// vm.compiler2.enabled", "// vm.flavor == \"server\""):
            self.assertIsNotNone(tier1.runs(test("main T")))
            self.assertIsNone(tier1.runs(test("main T") + body), body)

    def test_not_a_test(self):
        self.assertIsNone(tier1.runs("public class T { /* @run main T */ }"))


class Tests(unittest.TestCase):
    def tarball(self, d, files):
        path = os.path.join(d, "src.tar.xz")
        with tarfile.open(path, "w:xz") as t:
            for name, text in files:
                data = text.encode()
                info = tarfile.TarInfo(f"jdk/test/jdk/{name}")
                info.size = len(data)
                t.addfile(info, io.BytesIO(data))
        return path

    def test_only_tier1_directories(self):
        names = ("java/util/D.java", "java/lang/A.java", "java/lang/management/B.java", "java/net/C.java")
        with tempfile.TemporaryDirectory() as d:
            path = self.tarball(d, [(n, test("main " + os.path.basename(n)[:-5])) for n in names])
            self.assertEqual(tier1.scan(path, "jdk")[0], ["run java/lang/A.java A", "run java/util/D.java D"])

    def test_runs_keep_the_order_of_the_file(self):
        text = test("main T 100", " * @run main T 200\n")
        with tempfile.TemporaryDirectory() as d:
            path = self.tarball(d, [("java/lang/T.java", text)])
            self.assertEqual(tier1.scan(path, "jdk")[0], ["run java/lang/T.java T 200", "run java/lang/T.java T 100"])


    def test_tests_that_name_the_compilers_are_listed_apart(self):
        files = [("java/lang/A.java", test("main A")), ("java/lang/B.java", test("main B") + "// -Xcomp"),
                 ("java/lang/E.java", test("main E") + "// -Xcomp @library /lib"),
                 ("java/net/C.java", test("main C") + "// -Xcomp")]
        with tempfile.TemporaryDirectory() as d:
            path = self.tarball(d, files)
            self.assertEqual(tier1.scan(path, "jdk"),
                             (["run java/lang/A.java A"], ["java/lang/B.java", "java/lang/E.java"], ["java/lang/B.java"]))


class List(unittest.TestCase):
    def test_list_names_the_pinned_release(self):
        with open(LIST) as f:
            lines = f.read().splitlines()
        self.assertIn(pins.SRC_NAME, lines[0])
        runs = [line for line in lines if line.startswith("run ")]
        self.assertEqual(lines[1].split()[1], str(len(runs)))
        paths = [line.split()[1] for line in runs]
        self.assertEqual(paths, sorted(paths))
        for line in runs:
            self.assertTrue(line.split()[1].startswith(tier1.DIRS), line)
        server = [line for line in lines if line.startswith("#   ")]
        alone = [line for line in server if line.endswith(" +")]
        self.assertIn(f"# {len(server)} tests name the compilers", "\n".join(lines))
        self.assertIn(f" {len(alone)} of them are left out by that rule alone", "\n".join(lines))
        self.assertFalse({line.split()[1] for line in server} & set(paths))


if __name__ == "__main__":
    unittest.main()
