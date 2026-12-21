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
"""The zlib the OpenJDK build compiles in: the pin is the release the
CPython build pins, and bundle() puts the library, and nothing else of the
release, where OpenJDK looks for it, under the names OpenJDK gives them."""

import os
import re
import tempfile
import unittest
from unittest import mock

from nonos_java import bundled_zlib, pins

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


class Pin(unittest.TestCase):
    def test_same_release_as_cpython(self):
        with open(os.path.join(ROOT, "userland/nonos_cpython/build.sh")) as f:
            text = f.read()
        self.assertEqual(re.search(r"^ZLIB=(\S+)$", text, re.MULTILINE).group(1), pins.ZLIB_VERSION)
        self.assertEqual(re.search(r"^ZLIB_SHA=(\S+)$", text, re.MULTILINE).group(1), pins.ZLIB_SHA256)

    def test_url(self):
        # zlib.net cut the download short on CI runners, a different hash each run.
        self.assertEqual(pins.ZLIB_URL, "https://github.com/madler/zlib/releases/download/v1.3.1/zlib-1.3.1.tar.gz")

    def test_refuses_wrong_sha(self):
        with tempfile.TemporaryDirectory() as d:
            with open(os.path.join(d, pins.ZLIB_TARBALL), "wb") as f:
                f.write(b"not the release")
            with mock.patch.object(bundled_zlib.tree, "unpack") as unpacked, self.assertRaises(SystemExit):
                bundled_zlib.release(os.path.join(d, "out"), d)
            unpacked.assert_not_called()


class Bundle(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.zlib = os.path.join(self.dir.name, "zlib")
        self.jdk = os.path.join(self.dir.name, "jdk")
        os.makedirs(os.path.join(self.zlib, "contrib"))
        os.makedirs(os.path.join(self.jdk, "src/java.base/share/native/libzip"))
        for n in ("adler32.c", "crc32.c", "crc32.h", "inflate.c", "zlib.h", "configure", "contrib/x.c"):
            with open(os.path.join(self.zlib, n), "w") as f:
                f.write(n)

    def tearDown(self):
        self.dir.cleanup()

    def test_library_under_openjdk_names(self):
        dest = bundled_zlib.bundle(self.zlib, self.jdk)
        self.assertEqual(dest, os.path.join(self.jdk, bundled_zlib.PLACE))
        self.assertEqual(sorted(os.listdir(dest)), ["crc32.h", "inflate.c", "zadler32.c", "zcrc32.c", "zlib.h"])
        with open(os.path.join(dest, "zadler32.c")) as f:
            self.assertEqual(f.read(), "adler32.c")

    def test_existing_copy_is_kept(self):
        dest = os.path.join(self.jdk, bundled_zlib.PLACE)
        os.makedirs(dest)
        self.assertEqual(bundled_zlib.bundle(self.zlib, self.jdk), dest)
        self.assertEqual(os.listdir(dest), [])

    def test_refuses_other_trees(self):
        with self.assertRaises(SystemExit):
            bundled_zlib.bundle(self.zlib, self.dir.name)
        os.remove(os.path.join(self.zlib, "inflate.c"))
        with self.assertRaises(SystemExit):
            bundled_zlib.bundle(self.zlib, self.jdk)


if __name__ == "__main__":
    unittest.main()
