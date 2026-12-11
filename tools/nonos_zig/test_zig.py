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
"""The pin names one release and its tarball; the unpack keeps every member
inside the tree and refuses links and escapes; a cached tarball whose
sha256 is not the pinned one is refused before anything is unpacked."""

import io
import os
import tarfile
import tempfile
import unittest
from unittest import mock

from nonos_zig import pins, toolchain


def tarball(path, members):
    with tarfile.open(path, "w:xz") as t:
        for name, data, kind in members:
            info = tarfile.TarInfo(name)
            info.type = kind
            info.mode = 0o755
            if kind == tarfile.SYMTYPE:
                info.linkname = "/etc/passwd"
                t.addfile(info)
            else:
                info.size = len(data)
                t.addfile(info, io.BytesIO(data))


class Pin(unittest.TestCase):
    def test_one_release(self):
        self.assertIn(pins.VERSION, pins.URL)
        self.assertTrue(pins.URL.endswith(pins.TARBALL))
        self.assertTrue(pins.URL.startswith("https://ziglang.org/download/"))
        self.assertRegex(pins.SHA256, r"^[0-9a-f]{64}$")


class Unpack(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.root = self.dir.name

    def tearDown(self):
        self.dir.cleanup()

    def make(self, members):
        path = os.path.join(self.root, "z.tar.xz")
        tarball(path, members)
        return path

    def test_tree_and_zig(self):
        path = self.make([(f"{pins.NAME}/zig", b"\x7fELF", tarfile.REGTYPE),
                          (f"{pins.NAME}/lib/std/std.zig", b"//", tarfile.REGTYPE)])
        zig = toolchain.unpack(path, os.path.join(self.root, "out"))
        self.assertTrue(os.access(zig, os.X_OK))
        self.assertTrue(os.path.isfile(os.path.join(os.path.dirname(zig), "lib/std/std.zig")))
        self.assertEqual(zig, toolchain.unpack(path, os.path.join(self.root, "out")))

    def test_refuses_link(self):
        path = self.make([(f"{pins.NAME}/zig", b"", tarfile.SYMTYPE)])
        with self.assertRaises(SystemExit):
            toolchain.unpack(path, os.path.join(self.root, "out"))

    def test_refuses_other_root(self):
        path = self.make([("elsewhere/zig", b"x", tarfile.REGTYPE)])
        with self.assertRaises(SystemExit):
            toolchain.unpack(path, os.path.join(self.root, "out"))

    def test_refuses_escape(self):
        path = self.make([(f"{pins.NAME}/../../escaped", b"x", tarfile.REGTYPE)])
        with self.assertRaises(SystemExit):
            toolchain.unpack(path, os.path.join(self.root, "out"))
        self.assertFalse(os.path.exists(os.path.join(self.root, "escaped")))

    def test_refuses_wrong_sha(self):
        cache = os.path.join(self.root, "cache")
        os.makedirs(cache)
        with open(os.path.join(cache, pins.TARBALL), "wb") as f:
            f.write(b"not the release")
        with mock.patch.object(toolchain, "unpack") as unpacked, self.assertRaises(SystemExit):
            toolchain.toolchain(os.path.join(self.root, "out"), cache)
        unpacked.assert_not_called()


if __name__ == "__main__":
    unittest.main()
