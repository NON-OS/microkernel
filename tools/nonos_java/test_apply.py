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
"""apply.py on a made tarball and a made series: only the changed files are
taken out, a series that fits applies, a patch whose context moved is
refused (no fuzz), and a file the tarball lacks is refused by name."""

import io
import os
import tarfile
import tempfile
import unittest

from nonos_java import apply

OLD = "one\ntwo\nthree\nfour\nfive\n"
PATCH = """src: change two

Why it changes.

--- a/src/a.c
+++ b/src/a.c
@@ -1,5 +1,5 @@
 one
-two
+TWO
 three
 four
 five
"""


class Apply(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.root = self.dir.name
        self.patches = os.path.join(self.root, "patches")
        os.makedirs(self.patches)
        with open(os.path.join(self.patches, "0001-two.patch"), "w") as f:
            f.write(PATCH)

    def tearDown(self):
        self.dir.cleanup()

    def tarball(self, files):
        path = os.path.join(self.root, "src.tar.xz")
        with tarfile.open(path, "w:xz") as t:
            for name, data in files.items():
                info = tarfile.TarInfo(f"jdk/{name}")
                info.size = len(data)
                t.addfile(info, io.BytesIO(data.encode()))
        return path

    def test_series_applies(self):
        path = self.tarball({"src/a.c": OLD, "src/b.c": "untouched\n"})
        self.assertEqual(apply.check(path, "jdk", self.patches), (1, 1))

    def test_only_changed_files_are_taken(self):
        path = self.tarball({"src/a.c": OLD, "src/b.c": "untouched\n"})
        out = os.path.join(self.root, "out")
        apply.extract(path, "jdk", ["src/a.c"], out)
        self.assertEqual(os.listdir(os.path.join(out, "src")), ["a.c"])

    def test_moved_context_is_refused(self):
        path = self.tarball({"src/a.c": OLD.replace("four", "FOUR")})
        with self.assertRaises(SystemExit):
            apply.check(path, "jdk", self.patches)

    def test_missing_file_is_refused(self):
        path = self.tarball({"src/b.c": "untouched\n"})
        with self.assertRaises(SystemExit) as e:
            apply.check(path, "jdk", self.patches)
        self.assertIn("src/a.c", str(e.exception))


if __name__ == "__main__":
    unittest.main()
