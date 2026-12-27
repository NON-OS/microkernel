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
"""The source release of the pinned Zig, whose library carries the std
tests: one pin of the same version, held to its sha256, unpacked whole into
a directory of its own, and found there again without a second unpack."""

import os
import tarfile
import tempfile
import unittest
from unittest import mock

from nonos_zig import pins, toolchain
from nonos_zig.test_zig import tarball


class SourcePin(unittest.TestCase):
    def test_same_version(self):
        self.assertIn(pins.VERSION, pins.SRC_URL)
        self.assertTrue(pins.SRC_URL.endswith(pins.SRC_TARBALL))
        self.assertTrue(pins.SRC_URL.startswith("https://ziglang.org/download/"))
        self.assertRegex(pins.SRC_SHA256, r"^[0-9a-f]{64}$")
        self.assertNotEqual(pins.SRC_SHA256, pins.release("Linux", "x86_64")[3])


class Source(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.root = self.dir.name
        self.cache = os.path.join(self.root, "cache")
        os.makedirs(self.cache)

    def tearDown(self):
        self.dir.cleanup()

    def test_library_dir(self):
        path = os.path.join(self.cache, pins.SRC_TARBALL)
        tarball(path, [(f"{pins.SRC_NAME}/lib/std/std.zig", b"//", tarfile.REGTYPE)])
        with mock.patch.object(toolchain, "fetch", return_value=path) as fetched:
            lib = toolchain.source(os.path.join(self.root, "out"), self.cache)
            again = toolchain.source(os.path.join(self.root, "out"), self.cache)
        fetched.assert_called_with(self.cache, pins.SRC_TARBALL, pins.SRC_URL, pins.SRC_SHA256)
        self.assertEqual(lib, os.path.join(self.root, "out", pins.SRC_NAME, "lib"))
        self.assertEqual(lib, again)
        self.assertTrue(os.path.isfile(os.path.join(lib, "std/std.zig")))

    def test_refuses_the_binary_root(self):
        path = os.path.join(self.cache, pins.SRC_TARBALL)
        binary = pins.release("Linux", "x86_64")[0]
        tarball(path, [(f"{binary}/lib/std/std.zig", b"//", tarfile.REGTYPE)])
        with mock.patch.object(toolchain, "fetch", return_value=path), self.assertRaises(SystemExit):
            toolchain.source(os.path.join(self.root, "out"), self.cache)

    def test_refuses_wrong_sha(self):
        with open(os.path.join(self.cache, pins.SRC_TARBALL), "wb") as f:
            f.write(b"not the source release")
        with mock.patch.object(toolchain, "unpack") as unpacked, self.assertRaises(SystemExit):
            toolchain.source(os.path.join(self.root, "out"), self.cache)
        unpacked.assert_not_called()


if __name__ == "__main__":
    unittest.main()
