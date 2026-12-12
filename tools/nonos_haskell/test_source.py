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
"""source.py and pins.py: every archive is a file of the release site held
to a sha256, the Nix build fetches the same files, and the source and
testsuite tarballs are unpacked once into one marked tree, every member a
file or directory inside it."""

import io
import os
import re
import tarfile
import tempfile
import unittest

from nonos_haskell import pins, source

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def tarball(path, members):
    """MEMBERS: (name, bytes) a file, (name, ("link", target)) a hard link,
    (name, ("symlink", target)) a symbolic link."""
    with tarfile.open(path, "w:gz") as t:
        for name, data in members:
            info = tarfile.TarInfo(name)
            if isinstance(data, tuple):
                info.type = tarfile.LNKTYPE if data[0] == "link" else tarfile.SYMTYPE
                info.linkname = data[1]
                t.addfile(info)
                continue
            info.size = len(data)
            t.addfile(info, io.BytesIO(data))


WHOLE = [(f"{pins.NAME}/configure", b"#!/bin/sh\n"), (f"{pins.NAME}/rts/configure", b"#!/bin/sh\n")]
TESTS = [(f"{pins.NAME}/testsuite/tests/a/b.hs", b"main = pure ()\n")]


class Source(unittest.TestCase):
    def test_each_archive_is_a_release_file_with_a_sha256(self):
        self.assertEqual(sorted(pins.ARCHIVES), ["boot", "hadrian", "src", "testsuite"])
        for a in pins.ARCHIVES.values():
            self.assertTrue(a.url.startswith(pins.BASE + "/"), a.url)
            self.assertTrue(a.url.endswith("/" + a.file), a.url)
            self.assertRegex(a.sha256, r"^[0-9a-f]{64}$")

    def test_nix_fetches_the_same_files(self):
        with open(os.path.join(ROOT, "tools", "nix", "haskell-test.nix"), encoding="utf-8") as f:
            nix = f.read()
        fetched = re.findall(r'url = "([^"]+)";\s*sha256 = "([0-9a-f]{64})";', nix)
        self.assertEqual(sorted(fetched), sorted((a.url, a.sha256) for a in pins.ARCHIVES.values()))
        for a in pins.ARCHIVES.values():
            self.assertIn(f"$TMPDIR/dl/{a.file}", nix)

    def test_another_sha256_is_never_taken(self):
        with tempfile.TemporaryDirectory() as d:
            with open(os.path.join(d, pins.ARCHIVES["src"].file), "wb") as f:
                f.write(b"not the release")
            with self.assertRaisesRegex(SystemExit, "not the pinned"):
                source.tarball("src", d)

    def test_the_tree_is_unpacked_once_and_marked(self):
        with tempfile.TemporaryDirectory() as d:
            src, tests = os.path.join(d, "s.tar.gz"), os.path.join(d, "t.tar.gz")
            tarball(src, WHOLE)
            tarball(tests, TESTS)
            root = source.unpack([src, tests], d)
            self.assertTrue(source.whole(root))
            with open(os.path.join(root, "testsuite/tests/a/b.hs"), "rb") as f:
                self.assertEqual(f.read(), b"main = pure ()\n")
            os.remove(src)
            self.assertEqual(source.unpack([src, tests], d), root)

    def test_a_member_outside_the_tree_or_a_tree_not_whole_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            tar = os.path.join(d, "t.tar.gz")
            tarball(tar, [(f"{pins.NAME}/../evil", b"x")])
            with self.assertRaisesRegex(SystemExit, "leaves the tree"):
                source.unpack([tar], d)
            tarball(tar, [("other/configure", b"x")])
            with self.assertRaisesRegex(SystemExit, "not a file, directory or hard link under"):
                source.unpack([tar], d)
            tarball(tar, WHOLE)
            with self.assertRaisesRegex(SystemExit, "no testsuite/tests"):
                source.unpack([tar], d)
            tarball(tar, WHOLE + [(f"{pins.NAME}/s", ("symlink", "configure"))])
            with self.assertRaisesRegex(SystemExit, "not a file, directory or hard link"):
                source.unpack([tar], d)
            tarball(tar, WHOLE + [(f"{pins.NAME}/l", ("link", "/etc/passwd"))])
            with self.assertRaisesRegex(SystemExit, "no file before it"):
                source.unpack([tar], d)
            tarball(tar, WHOLE + [(f"{pins.NAME}/l", ("link", f"{pins.NAME}/../../x"))])
            with self.assertRaisesRegex(SystemExit, "leaves the tree"):
                source.unpack([tar], d)
            self.assertFalse(os.path.exists(os.path.join(d, pins.NAME)))

    def test_a_hard_link_is_a_copy_of_the_file_before_it(self):
        with tempfile.TemporaryDirectory() as d:
            src, tests = os.path.join(d, "s.tar.gz"), os.path.join(d, "t.tar.gz")
            tarball(src, WHOLE + [(f"{pins.NAME}/a.cabal", b"name: a\n"),
                                  (f"{pins.NAME}/b/a.cabal", ("link", f"{pins.NAME}/a.cabal"))])
            tarball(tests, TESTS)
            root = source.unpack([src, tests], d)
            with open(os.path.join(root, "b", "a.cabal"), "rb") as f:
                self.assertEqual(f.read(), b"name: a\n")
            self.assertFalse(os.path.islink(os.path.join(root, "b", "a.cabal")))


if __name__ == "__main__":
    unittest.main()
