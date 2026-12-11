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
"""The pins name one source release and one boot JDK, each on a host of its
own and held to a sha256; the unpack keeps every member inside the tree,
takes a link only where asked and only when it stays inside, and a cached
tarball whose sha256 is not the pinned one is refused before any unpack."""

import io
import os
import tarfile
import tempfile
import unittest
from unittest import mock

from nonos_java import pins, tree


def tarball(path, members):
    with tarfile.open(path, "w:gz") as t:
        for name, data, kind in members:
            info = tarfile.TarInfo(name)
            info.type = kind
            info.mode = 0o755
            if kind == tarfile.SYMTYPE:
                info.linkname = data
                t.addfile(info)
            else:
                info.size = len(data)
                t.addfile(info, io.BytesIO(data))


class Pin(unittest.TestCase):
    def test_source(self):
        self.assertTrue(pins.SRC_URL.startswith("https://deb.debian.org/debian/pool/main/o/openjdk-25/"))
        self.assertTrue(pins.SRC_URL.endswith(pins.SRC_TARBALL))
        self.assertIn(pins.VERSION, pins.SRC_TARBALL)
        self.assertEqual(pins.SRC_NAME, "openjdk-25-25.0.5+8")
        self.assertRegex(pins.SRC_SHA256, r"^[0-9a-f]{64}$")

    def test_boot_jdk(self):
        self.assertTrue(pins.BOOT_URL.startswith("https://download.java.net/java/GA/"))
        self.assertTrue(pins.BOOT_URL.endswith(pins.BOOT_TARBALL))
        self.assertIn("linux-x64", pins.BOOT_TARBALL)
        self.assertRegex(pins.BOOT_SHA256, r"^[0-9a-f]{64}$")
        self.assertNotEqual(pins.BOOT_SHA256, pins.SRC_SHA256)

    def test_boot_jdk_builds_the_source(self):  # the release before it, or its own
        self.assertEqual(int(pins.BOOT_VERSION.split(".")[0]), pins.FEATURE)
        self.assertEqual(int(pins.VERSION.split(".")[0]), pins.FEATURE)


class Unpack(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.root = self.dir.name
        self.out = os.path.join(self.root, "out")

    def tearDown(self):
        self.dir.cleanup()

    def make(self, members):
        path = os.path.join(self.root, "t.tar.gz")
        tarball(path, members)
        return path

    def test_tree_once(self):
        path = self.make([("jdk/configure", b"#!/bin/sh\n", tarfile.REGTYPE),
                          ("jdk/src/a/B.java", b"class B {}", tarfile.REGTYPE)])
        root = tree.unpack(path, self.out, "jdk")
        self.assertTrue(os.access(os.path.join(root, "configure"), os.X_OK))
        self.assertTrue(os.path.isfile(os.path.join(root, "src/a/B.java")))
        self.assertEqual(root, tree.unpack(path, self.out, "jdk"))

    def test_link_only_where_asked(self):
        path = self.make([("jdk/legal/a/LICENSE", b"x", tarfile.REGTYPE),
                          ("jdk/legal/b/LICENSE", "../a/LICENSE", tarfile.SYMTYPE)])
        with self.assertRaises(SystemExit):
            tree.unpack(path, self.out, "jdk")
        root = tree.unpack(path, self.out, "jdk", links=True)
        with open(os.path.join(root, "legal/b/LICENSE"), "rb") as f:
            self.assertEqual(f.read(), b"x")

    def test_refuses_link_out_of_the_tree(self):
        for target in ("/etc/passwd", "../../../outside"):
            path = self.make([("jdk/bin/java", target, tarfile.SYMTYPE)])
            with self.assertRaises(SystemExit):
                tree.unpack(path, self.out, "jdk", links=True)

    def test_refuses_other_root(self):
        path = self.make([("elsewhere/configure", b"x", tarfile.REGTYPE)])
        with self.assertRaises(SystemExit):
            tree.unpack(path, self.out, "jdk")

    def test_refuses_escape(self):
        path = self.make([("jdk/../../escaped", b"x", tarfile.REGTYPE)])
        with self.assertRaises(SystemExit):
            tree.unpack(path, self.out, "jdk")
        self.assertFalse(os.path.exists(os.path.join(self.root, "escaped")))

    def test_refuses_wrong_sha(self):
        cache = os.path.join(self.root, "cache")
        os.makedirs(cache)
        for name, get in ((pins.SRC_TARBALL, tree.source), (pins.BOOT_TARBALL, tree.boot_jdk)):
            with open(os.path.join(cache, name), "wb") as f:
                f.write(b"not the release")
            with mock.patch.object(tree, "unpack") as unpacked, self.assertRaises(SystemExit):
                get(self.out, cache)
            unpacked.assert_not_called()


if __name__ == "__main__":
    unittest.main()
