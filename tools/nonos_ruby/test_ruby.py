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
"""The pin names one stable release and its tarball on cache.ruby-lang.org;
the unpack keeps every member inside the tree, with the times the release
gives, refuses links and escapes, and is whole only once marked with the
pinned sha256; a cached tarball with another sha256 is refused unpacked."""

import io
import os
import tarfile
import tempfile
import unittest
from unittest import mock

from nonos_ruby import pins, source


def tarball(path, members):
    with tarfile.open(path, "w:xz") as t:
        for name, data, kind in members:
            info = tarfile.TarInfo(name)
            info.type = kind
            info.mode = 0o755 if name.endswith("configure") else 0o644
            info.mtime = 1_700_000_000
            if kind == tarfile.SYMTYPE:
                info.linkname = "/etc/passwd"
                t.addfile(info)
            else:
                info.size = len(data)
                t.addfile(info, io.BytesIO(data))


class Pin(unittest.TestCase):
    def test_one_stable_release(self):
        self.assertRegex(pins.VERSION, r"^\d+\.\d+\.\d+$")
        self.assertEqual(pins.NAME, "ruby-" + pins.VERSION)
        self.assertTrue(pins.URL.endswith("/" + pins.TARBALL))
        series = pins.VERSION.rsplit(".", 1)[0]
        self.assertEqual(pins.URL, f"https://cache.ruby-lang.org/pub/ruby/{series}/{pins.TARBALL}")
        self.assertRegex(pins.SHA256, r"^[0-9a-f]{64}$")


class Unpack(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.root = self.dir.name
        self.out = os.path.join(self.root, "out")

    def tearDown(self):
        self.dir.cleanup()

    def make(self, members):
        path = os.path.join(self.root, "r.tar.xz")
        tarball(path, members)
        return path

    def test_tree_times_and_mark(self):
        path = self.make([(f"{pins.NAME}/configure", b"#!/bin/sh\n", tarfile.REGTYPE),
                          (f"{pins.NAME}/lib/set.rb", b"# set\n", tarfile.REGTYPE)])
        tree = source.unpack(path, self.out)
        self.assertTrue(os.access(os.path.join(tree, "configure"), os.X_OK))
        self.assertFalse(os.access(os.path.join(tree, "lib/set.rb"), os.X_OK))
        self.assertEqual(int(os.stat(os.path.join(tree, "lib/set.rb")).st_mtime), 1_700_000_000)
        self.assertTrue(os.path.isfile(os.path.join(tree, source.MARK)))
        self.assertEqual(tree, source.unpack(path, self.out))

    def test_tree_unmarked_or_of_another_pin_is_unpacked_again(self):
        path = self.make([(f"{pins.NAME}/configure", b"#!/bin/sh\n", tarfile.REGTYPE)])
        stale = os.path.join(self.out, pins.NAME)
        for mark in ({}, {source.MARK: "0" * 64 + "\n"}):
            os.makedirs(stale, exist_ok=True)
            for name, text in {"left-over": "from a run that stopped", **mark}.items():
                with open(os.path.join(stale, name), "w", encoding="ascii") as f:
                    f.write(text)
            tree = source.unpack(path, self.out)
            self.assertFalse(os.path.exists(os.path.join(tree, "left-over")), mark)
            self.assertTrue(os.path.isfile(os.path.join(tree, "configure")))

    def test_refuses_tree_without_configure(self):
        path = self.make([(f"{pins.NAME}/lib/set.rb", b"# set\n", tarfile.REGTYPE)])
        with self.assertRaises(SystemExit):
            source.unpack(path, self.out)
        self.assertFalse(os.path.exists(os.path.join(self.out, pins.NAME)))

    def test_refuses_link(self):
        path = self.make([(f"{pins.NAME}/configure", b"", tarfile.SYMTYPE)])
        with self.assertRaises(SystemExit):
            source.unpack(path, self.out)

    def test_refuses_other_root(self):
        path = self.make([("elsewhere/configure", b"x", tarfile.REGTYPE)])
        with self.assertRaises(SystemExit):
            source.unpack(path, self.out)

    def test_refuses_escape(self):
        path = self.make([(f"{pins.NAME}/../../escaped", b"x", tarfile.REGTYPE)])
        with self.assertRaises(SystemExit):
            source.unpack(path, self.out)
        self.assertFalse(os.path.exists(os.path.join(self.root, "escaped")))

    def test_refuses_wrong_sha(self):
        cache = os.path.join(self.root, "cache")
        os.makedirs(cache)
        with open(os.path.join(cache, pins.TARBALL), "wb") as f:
            f.write(b"not the release")
        with mock.patch.object(source, "unpack") as unpacked, self.assertRaises(SystemExit):
            source.source(self.out, cache)
        unpacked.assert_not_called()


if __name__ == "__main__":
    unittest.main()
