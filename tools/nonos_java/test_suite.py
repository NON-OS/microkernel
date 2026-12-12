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
"""jtreg.py, pack.py and relink.py of java-test: the run lines kept and
the bad ones refused, the directories and data a run needs, the files of
the pack with the image bin/ left out and a link out of the image
refused, and the link command of the launcher with its main.o and its
output replaced."""

import io
import os
import tarfile
import tempfile
import unittest

from nonos_java import jtreg, pack, relink


class Jtreg(unittest.TestCase):
    def test_runs_and_needs(self):
        lines = jtreg.runs("# c\nrun a/b/T.java T 1  2\n\nrun a/U.java U\n")
        self.assertEqual(lines, ["run a/b/T.java T 1 2", "run a/U.java U"])
        self.assertEqual(jtreg.wanted(lines), ({"a/b", "a"}, set(jtreg.DATA)))
        for bad in ("run ../x/T.java T", "run /a/T.java T", "run a//T.java T", "run a/T.class T", "run a/T.java"):
            with self.assertRaises(SystemExit):
                jtreg.runs(bad)

    def test_take_writes_the_directory_of_each_test_alone(self):
        with tempfile.TemporaryDirectory() as d:
            ball = os.path.join(d, "src.tar")
            with tarfile.open(ball, "w") as t:
                for name in ("test/jdk/a/T.java", "test/jdk/a/T.properties", "test/jdk/a/sub/V.java",
                             "test/jdk/b/W.java", jtreg.DATA[0]):
                    data = name.encode()
                    info = tarfile.TarInfo(f"r/{name}")
                    info.size = len(data)
                    t.addfile(info, io.BytesIO(data))
            out = os.path.join(d, "out")
            self.assertEqual(jtreg.take(ball, "r", ["run a/T.java T"], out), 3)
            self.assertTrue(os.path.isfile(os.path.join(out, "test/jdk/a/T.properties")))
            self.assertFalse(os.path.exists(os.path.join(out, "test/jdk/a/sub")))
            with self.assertRaises(SystemExit):
                jtreg.take(ball, "r", ["run c/X.java X"], os.path.join(d, "again"))


class Pack(unittest.TestCase):
    def test_carried(self):
        with tempfile.TemporaryDirectory() as d:
            for name in ("jdk/lib/modules", "jdk/bin/java", "jdk/conf/a", "s/jtreg/cases.txt", "k/kotlin-stdlib.jar",
                         "k/kotlin-test.jar") + tuple(f"s/{n}" for n in pack.SUITE):
                os.makedirs(os.path.dirname(os.path.join(d, name)), exist_ok=True)
                with open(os.path.join(d, name), "w") as f:
                    f.write(name)
            os.symlink("../conf/a", os.path.join(d, "jdk/lib/a"))
            j, s, k = (os.path.join(d, n) for n in ("jdk", "s", "k"))
            names = [n for n, _ in pack.carried(j, s)]
            self.assertEqual(sorted(names), sorted(["jdk/conf/a", "jdk/lib/a", "jdk/lib/modules", "jtreg/cases.txt",
                                                    *pack.SUITE]))
            self.assertEqual(len(pack.carried(j, s, k)), len(names) + 2)
            with self.assertRaises(pack.Refused):
                pack.carried(s, s)
            os.remove(os.path.join(d, "k/kotlin-test.jar"))
            with self.assertRaises(pack.Refused):
                pack.carried(j, s, k)
            os.symlink(os.path.join(d, "s/hello.jar"), os.path.join(d, "jdk/lib/out"))
            with self.assertRaises(pack.Refused):
                pack.tree(j, "jdk")


class Relink(unittest.TestCase):
    def test_words_and_rewrite(self):
        cwd, w = relink.words("cd /b/x ; clang -o out/java a.o lib/main.o -lz")
        self.assertEqual(cwd, "/b/x")
        new, main = relink.rewrite(w, "/o/r.main.o", "/o/runner.o", "/o/java-test")
        self.assertEqual(main, "lib/main.o")
        self.assertEqual(new, ["clang", "-o", "/o/java-test", "a.o", "/o/r.main.o", "/o/runner.o", "-lz"])
        self.assertEqual(relink.words("cd /b/x; ld main.o -o 'a;b'"), ("/b/x", ["ld", "main.o", "-o", "a;b"]))
        for bad in ("ld main.o -o x && rm y", "cd d ; ld a ; ld b", "ld main.o -o x;rm y",
                    "ld main.o -o x||rm y", "ld main.o -o x|tee y", "ld main.o -o x &"):
            with self.assertRaises(relink.Refused):
                relink.words(bad)
        for bad in (["ld", "a.o", "-o", "x"], ["ld", "main.o", "b/main.o", "-o", "x"], ["ld", "main.o", "-o"]):
            with self.assertRaises(relink.Refused):
                relink.rewrite(bad, "r", "n", "o")

    def test_expand_reads_at_files_in_the_directory(self):
        with tempfile.TemporaryDirectory() as d:
            with open(os.path.join(d, "objs"), "w") as f:
                f.write("x.o 'y z.o'\n")
            self.assertEqual(relink.expand(["ld", "@objs", "-o", "o"], d), ["ld", "x.o", "y z.o", "-o", "o"])


if __name__ == "__main__":
    unittest.main()
