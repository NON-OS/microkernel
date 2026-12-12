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
"""The pins of the Kotlin compiler and the unpack of its zip: a tree under
the one top directory with its scripts executable, made once; a member
outside the top, one that leaves the tree and a link each refused; and a
cached zip whose sha256 is not the pinned one refused before the unpack."""

import hashlib
import os
import re
import stat
import tempfile
import unittest
import zipfile

from nonos_kotlin import pins, tree


def _zip(path, members):
    """A zip at `path` of (name, data, mode) members; data None is a directory."""
    with zipfile.ZipFile(path, "w") as z:
        for name, data, mode in members:
            info = zipfile.ZipInfo(name)
            info.external_attr = mode << 16
            z.writestr(info, b"" if data is None else data)
    return path


GOOD = [
    ("kotlinc/", None, stat.S_IFDIR | 0o755),
    ("kotlinc/build.txt", b"2.5.0", stat.S_IFREG | 0o644),
    ("kotlinc/bin/kotlinc", b"#!/bin/sh\n", stat.S_IFREG | 0o755),
    ("kotlinc/lib/kotlin-stdlib.jar", b"PK", stat.S_IFREG | 0o644),
]


class Pins(unittest.TestCase):
    def test_the_pin_names_one_release(self):
        self.assertRegex(pins.SHA256, r"^[0-9a-f]{64}$")
        self.assertTrue(re.fullmatch(r"2\.\d+\.\d+", pins.VERSION))
        self.assertIn(f"/v{pins.VERSION}/", pins.URL)
        self.assertTrue(pins.URL.endswith("/" + pins.ZIP))
        self.assertTrue(pins.URL.startswith("https://github.com/JetBrains/kotlin/releases/download/"))
        self.assertGreater(pins.SIZE, 0)


class Unpack(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.d = self.tmp.name

    def tearDown(self):
        self.tmp.cleanup()

    def test_a_tree_with_its_scripts_executable_made_once(self):
        z = _zip(os.path.join(self.d, "k.zip"), GOOD)
        root = tree.unpack(z, os.path.join(self.d, "out"), "kotlinc", "kotlinc-x")
        with open(os.path.join(root, "build.txt")) as f:
            self.assertEqual(f.read(), "2.5.0")
        self.assertTrue(os.access(os.path.join(root, "bin/kotlinc"), os.X_OK))
        self.assertFalse(os.access(os.path.join(root, "lib/kotlin-stdlib.jar"), os.X_OK))
        os.remove(z)
        self.assertEqual(tree.unpack(z, os.path.join(self.d, "out"), "kotlinc", "kotlinc-x"), root)

    def _refused(self, member, says):
        z = _zip(os.path.join(self.d, "bad.zip"), GOOD + [member])
        out = os.path.join(self.d, "out")
        with self.assertRaises(SystemExit) as e:
            tree.unpack(z, out, "kotlinc", "kotlinc-x")
        self.assertIn(says, str(e.exception))
        self.assertFalse(os.path.exists(os.path.join(out, "kotlinc-x")))

    def test_a_member_outside_the_top_is_refused(self):
        self._refused(("other/file", b"x", stat.S_IFREG | 0o644), "is not under kotlinc")

    def test_a_member_that_leaves_the_tree_is_refused(self):
        self._refused(("kotlinc/../../escape", b"x", stat.S_IFREG | 0o644), "leaves the tree")

    def test_a_link_is_refused(self):
        self._refused(("kotlinc/lib/link", b"/etc/passwd", stat.S_IFLNK | 0o777), "not a file or a directory")


class Fetch(unittest.TestCase):
    def test_a_cached_zip_of_other_bytes_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            cache = os.path.join(d, "cache")
            os.makedirs(cache)
            data = b"not the release"
            with open(os.path.join(cache, pins.ZIP), "wb") as f:
                f.write(data)
            with self.assertRaises(SystemExit) as e:
                tree.compiler(os.path.join(d, "out"), cache)
            self.assertIn(hashlib.sha256(data).hexdigest(), str(e.exception))
            self.assertFalse(os.path.exists(os.path.join(d, "out", pins.NAME)))


if __name__ == "__main__":
    unittest.main()
