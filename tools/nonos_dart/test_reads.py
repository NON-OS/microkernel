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
"""reads.py: the paths the gn files and the C++ of the runtime name, and the
DEPS entries those paths reach."""

import os
import tempfile
import unittest

from nonos_dart import deps, fake_tree, reads


class Reads(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.root = self.dir.name
        text, _ = fake_tree.make(self.root)
        self.entries = deps.load(text)[1]

    def tearDown(self):
        self.dir.cleanup()

    def write(self, rel, body):
        os.makedirs(os.path.dirname(os.path.join(self.root, rel)), exist_ok=True)
        with open(os.path.join(self.root, rel), "w", encoding="utf-8") as f:
            f.write(body)

    def reached(self):
        return reads.read_entries(self.root, self.entries, reads.named(self.root))

    def test_cut(self):
        self.assertEqual(reads.cut("buildtools/${host_os}-${host_cpu}/clang/bin"), "buildtools/linux-x64/clang/bin")
        self.assertEqual(reads.cut("third_party/zlib:zlib"), "third_party/zlib")
        self.assertEqual(reads.cut("buildtools/$other/x"), "buildtools")
        self.assertEqual(reads.cut("third_party/icu/"), "third_party/icu")
        self.assertEqual(reads.cut(":x"), "")

    def test_the_fake_tree(self):
        got = self.reached()
        self.assertEqual(got["third_party/zlib"], ["third_party/zlib"])
        self.assertEqual(got["third_party/boringssl/src"], ["third_party/boringssl"])
        self.assertEqual(got["buildtools/linux-x64/clang"], ["buildtools/linux-x64/clang/bin"])
        self.assertIn("buildtools/mac-x64/clang", got)
        self.assertIn("third_party/flute", got)
        self.assertNotIn("third_party/pkg/http", got)

    def test_an_include_directory_reads_only_what_is_included(self):
        self.assertNotIn("third_party/pkg/http", self.reached())
        self.write("runtime/vm/http.cc", '#include "third_party/pkg/http/h.h"\n')
        self.assertEqual(self.reached()["third_party/pkg/http"], ["third_party/pkg/http/h.h"])

    def test_a_path_from_the_file_is_followed(self):
        self.write("runtime/bin/x/BUILD.gn", 'deps = [ "../../../third_party/pkg/http:http" ]\n')
        self.assertEqual(self.reached()["third_party/pkg/http"], ["third_party/pkg/http"])
        self.write("runtime/vm/y.cc", '#include "../../third_party/pkg/http/y.h"\n')
        self.assertIn("third_party/pkg/http/y.h", self.reached()["third_party/pkg/http"])

    def test_a_directory_above_an_entry_reaches_it_only_with_a_build_file(self):
        self.write("runtime/bin/z.gn", 'deps = [ "//third_party/pkg" ]\n')
        self.assertNotIn("third_party/pkg/http", self.reached())
        self.write("third_party/pkg/BUILD.gn", "group(\"pkg\") {}\n")
        self.assertEqual(self.reached()["third_party/pkg/http"], ["third_party/pkg"])

    def test_the_deepest_entry_holds_a_path(self):
        self.entries.append({"path": "third_party", "type": "git"})
        got = self.reached()
        self.assertEqual(got["third_party"], ["third_party", "third_party/boringssl"])
        self.assertEqual(got["third_party/zlib"], ["third_party/zlib"])

    def test_files_outside_the_scope_are_not_read(self):
        self.write("pkg/BUILD.gn", 'deps = [ "//third_party/pkg/http" ]\n')
        self.write("runtime/bin/notes.txt", '"//third_party/pkg/http"\n')
        self.assertNotIn("third_party/pkg/http", self.reached())


if __name__ == "__main__":
    unittest.main()
