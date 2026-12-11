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
"""The unpack keeps every member inside the tree, with the times the
release gives, refuses links, other roots and escapes, and is whole only
once marked with the pinned sha256; a cached tarball with another sha256
is refused before anything is unpacked."""

import os
import tarfile
import tempfile
import unittest
from unittest import mock

from nonos_perl import source
from nonos_perl.test_perl import tarball


class Unpack(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.root = self.dir.name
        self.out = os.path.join(self.root, "out")

    def tearDown(self):
        self.dir.cleanup()

    def make(self, members):
        path = os.path.join(self.root, "p.tar.xz")
        tarball(path, members)
        return path

    def test_tree_times_and_mark(self):
        path = self.make([(f"{source.NAME}/Configure", b"#!/bin/sh\n", tarfile.REGTYPE),
                          (f"{source.NAME}/lib/strict.pm", b"1;\n", tarfile.REGTYPE)])
        tree = source.unpack(path, self.out)
        self.assertEqual(tree, os.path.join(self.out, source.NAME))
        self.assertTrue(os.access(os.path.join(tree, "Configure"), os.X_OK))
        self.assertFalse(os.access(os.path.join(tree, "lib/strict.pm"), os.X_OK))
        self.assertEqual(int(os.stat(os.path.join(tree, "lib/strict.pm")).st_mtime), 1_700_000_000)
        with open(os.path.join(tree, source.MARK), encoding="ascii") as f:
            self.assertEqual(f.read(), source.SHA256 + "\n")
        self.assertEqual(tree, source.unpack(path, self.out))

    def test_tree_unmarked_or_of_another_pin_is_unpacked_again(self):
        path = self.make([(f"{source.NAME}/Configure", b"#!/bin/sh\n", tarfile.REGTYPE)])
        stale = os.path.join(self.out, source.NAME)
        for mark in ({}, {source.MARK: "0" * 64 + "\n"}):
            os.makedirs(stale, exist_ok=True)
            for name, text in {"left-over": "from a run that stopped", **mark}.items():
                with open(os.path.join(stale, name), "w", encoding="ascii") as f:
                    f.write(text)
            tree = source.unpack(path, self.out)
            self.assertFalse(os.path.exists(os.path.join(tree, "left-over")), mark)
            self.assertTrue(os.path.isfile(os.path.join(tree, "Configure")))

    def test_refuses_tree_without_configure(self):
        path = self.make([(f"{source.NAME}/lib/strict.pm", b"1;\n", tarfile.REGTYPE)])
        with self.assertRaises(SystemExit):
            source.unpack(path, self.out)
        self.assertFalse(os.path.exists(os.path.join(self.out, source.NAME)))

    def test_refuses_link_other_root_and_escape(self):
        for members in ([(f"{source.NAME}/Configure", b"", tarfile.SYMTYPE)],
                        [("perl-5.0.0/Configure", b"x", tarfile.REGTYPE)],
                        [(f"{source.NAME}/../../escaped", b"x", tarfile.REGTYPE)]):
            with self.assertRaises(SystemExit):
                source.unpack(self.make(members), self.out)
            self.assertFalse(os.path.exists(os.path.join(self.out, source.NAME)), members)
        self.assertFalse(os.path.exists(os.path.join(self.root, "escaped")))

    def test_refuses_wrong_sha(self):
        cache = os.path.join(self.root, "cache")
        os.makedirs(cache)
        with open(os.path.join(cache, source.TARBALL), "wb") as f:
            f.write(b"not the release")
        with mock.patch.object(source, "unpack") as unpacked, self.assertRaises(SystemExit):
            source.source(self.out, cache)
        unpacked.assert_not_called()


if __name__ == "__main__":
    unittest.main()
