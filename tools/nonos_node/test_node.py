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
"""Each pin names one release and its tarball; the unpack keeps every member
inside the tree, takes only the parts asked for, adds a part asked for
later, and refuses links and escapes; a cached tarball whose sha256 is not
the pinned one is refused before anything is unpacked."""

import io
import os
import tarfile
import tempfile
import unittest
from unittest import mock

from nonos_node import pins, source

SRC = pins.Source("pkg-1", "pkg-1.tar.xz", "https://example.invalid/pkg-1.tar.xz", "0" * 64)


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
    def test_one_release_each(self):
        for src, version, host in ((pins.NODE, pins.VERSION, "https://nodejs.org/dist/"),
                                   (pins.LIBUV, pins.UV_VERSION, "https://dist.libuv.org/dist/")):
            self.assertTrue(src.url.startswith(f"{host}v{version}/"))
            self.assertTrue(src.url.endswith("/" + src.tarball))
            self.assertTrue(src.tarball.startswith(src.name + ".tar."))
            self.assertRegex(src.sha256, r"^[0-9a-f]{64}$")
        self.assertEqual(set(pins.SOURCES.values()), {pins.NODE, pins.LIBUV})


class Unpack(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.root = self.dir.name
        self.out = os.path.join(self.root, "out")

    def tearDown(self):
        self.dir.cleanup()

    def make(self, members):
        path = os.path.join(self.root, SRC.tarball)
        tarball(path, members)
        return path

    def has(self, name):
        return os.path.isfile(os.path.join(self.out, SRC.name, name))

    def test_whole_tree_once(self):
        path = self.make([("pkg-1/configure", b"#!", tarfile.REGTYPE),
                          ("pkg-1/deps/uv/src/a.c", b"//", tarfile.REGTYPE)])
        root = source.unpack(path, self.out, SRC)
        self.assertTrue(os.access(os.path.join(root, "configure"), os.X_OK))
        self.assertTrue(self.has("deps/uv/src/a.c"))
        os.remove(path)
        self.assertEqual(root, source.unpack(path, self.out, SRC, ("deps/uv",)))

    def test_parts_then_more(self):
        path = self.make([("pkg-1/deps/uv/a.c", b"//", tarfile.REGTYPE),
                          ("pkg-1/deps/uvwasi/b.c", b"//", tarfile.REGTYPE),
                          ("pkg-1/deps/v8/c.cc", b"//", tarfile.REGTYPE)])
        source.unpack(path, self.out, SRC, ("deps/uv",))
        self.assertTrue(self.has("deps/uv/a.c"))
        self.assertFalse(self.has("deps/uvwasi/b.c") or self.has("deps/v8/c.cc"))
        source.unpack(path, self.out, SRC, ("deps/v8",))
        self.assertTrue(self.has("deps/v8/c.cc") and self.has("deps/uv/a.c"))
        self.assertEqual(source.done(os.path.join(self.out, SRC.name)), {"deps/uv", "deps/v8"})

    def test_refuses_link_other_root_and_escape(self):
        for members in ([("pkg-1/x", b"", tarfile.SYMTYPE)],
                        [("elsewhere/x", b"x", tarfile.REGTYPE)],
                        [("pkg-1/../../escaped", b"x", tarfile.REGTYPE)]):
            with self.assertRaises(SystemExit):
                source.unpack(self.make(members), self.out, SRC, ("deps/uv",))
        self.assertFalse(os.path.exists(os.path.join(self.root, "escaped")))
        self.assertEqual(source.done(os.path.join(self.out, SRC.name)), set())

    def test_refuses_wrong_sha(self):
        cache = os.path.join(self.root, "cache")
        os.makedirs(cache)
        with open(os.path.join(cache, pins.NODE.tarball), "wb") as f:
            f.write(b"not the release")
        with mock.patch.object(source, "unpack") as unpacked, self.assertRaises(SystemExit):
            source.tree(pins.NODE, self.out, cache)
        unpacked.assert_not_called()


if __name__ == "__main__":
    unittest.main()
