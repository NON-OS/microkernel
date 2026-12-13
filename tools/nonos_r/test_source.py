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
"""pins.py and source.py: every archive is held to a sha256 and the Nix
build fetches the same files; another sha256 is refused; a tree is
unpacked once, every member a file or directory inside its top directory,
the links of pins.PASSED_LINKS left unmade and any other link refused."""

import io
import os
import re
import tarfile
import tempfile
import unittest

from nonos_r import pins, source

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def tarball(path, members):
    """MEMBERS: (name, bytes) a file, (name, ("symlink", target)) a link."""
    with tarfile.open(path, "w:gz") as t:
        for name, data in members:
            info = tarfile.TarInfo(name)
            if isinstance(data, tuple):
                info.type, info.linkname = tarfile.SYMTYPE, data[1]
                t.addfile(info)
                continue
            info.size = len(data)
            t.addfile(info, io.BytesIO(data))


class Source(unittest.TestCase):
    def test_each_archive_has_a_sha256_and_a_file_of_its_url(self):
        for a in pins.ARCHIVES.values():
            self.assertRegex(a.sha256, r"^[0-9a-f]{64}$")
            self.assertTrue(a.url.startswith("https://") and a.url.endswith("/" + a.file), a.url)
        self.assertEqual(set(pins.TREES) | {"pcre2-diff"}, set(pins.ARCHIVES))

    def test_nix_fetches_the_same_files(self):
        with open(os.path.join(ROOT, "tools", "nix", "r-test.nix"), encoding="utf-8") as f:
            nix = f.read()
        fetched = re.findall(r'url = "([^"]+)";\s*sha256 = "([0-9a-f]{64})";', nix)
        self.assertEqual(sorted(fetched), sorted((a.url, a.sha256) for a in pins.ARCHIVES.values()))

    def test_another_sha256_is_never_taken(self):
        with tempfile.TemporaryDirectory() as d:
            with open(os.path.join(d, pins.ARCHIVES["r"].file), "wb") as f:
                f.write(b"not the release")
            with self.assertRaisesRegex(SystemExit, "not the pinned"):
                source.tarball("r", d)

    def test_a_tree_is_unpacked_inside_its_top_directory(self):
        with tempfile.TemporaryDirectory() as d:
            tar = os.path.join(d, "r.tar.gz")
            tarball(tar, [(f"{pins.NAME}/configure", b"#!/bin/sh\n"), (f"{pins.NAME}/tests/a.R", b"1\n")])
            source.extract(tar, pins.NAME, os.path.join(d, "out"))
            with open(os.path.join(d, "out", pins.NAME, "tests", "a.R"), "rb") as f:
                self.assertEqual(f.read(), b"1\n")

    def test_a_member_outside_the_top_directory_is_refused(self):
        for name in (f"{pins.NAME}/../evil", "other/configure"):
            with tempfile.TemporaryDirectory() as d:
                tar = os.path.join(d, "r.tar.gz")
                tarball(tar, [(name, b"x")])
                with self.assertRaisesRegex(SystemExit, "leaves"):
                    source.extract(tar, pins.NAME, os.path.join(d, "out"))
                self.assertFalse(os.path.exists(os.path.join(d, "evil")))

    def test_a_link_is_refused_unless_passed_and_never_made(self):
        passed = f"{pins.NAME}/tests/Pkgs/pkgA"
        self.assertIn(passed, pins.PASSED_LINKS)
        with tempfile.TemporaryDirectory() as d:
            tar = os.path.join(d, "r.tar.gz")
            tarball(tar, [(passed, ("symlink", "/etc"))])
            source.extract(tar, pins.NAME, os.path.join(d, "out"))
            self.assertFalse(os.path.lexists(os.path.join(d, "out", passed)))
            tarball(tar, [(f"{pins.NAME}/l", ("symlink", "/etc/passwd"))])
            with self.assertRaisesRegex(SystemExit, "not a file or a directory"):
                source.extract(tar, pins.NAME, os.path.join(d, "out"))


if __name__ == "__main__":
    unittest.main()
