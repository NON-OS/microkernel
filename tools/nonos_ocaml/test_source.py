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
"""source.py and pins.py: the release is fetched from the places of pins.py
in turn, each held to the pinned sha256, and unpacked once, every member
inside the tree; a member that leaves it, or a tarball with no configure,
is refused."""

import io
import os
import re
import tarfile
import tempfile
import unittest
from unittest import mock

from nonos_ocaml import pins, source

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def tarball(path, members):
    with tarfile.open(path, "w:gz") as t:
        for name, data in members:
            info = tarfile.TarInfo(name)
            info.size = len(data)
            t.addfile(info, io.BytesIO(data))


class Source(unittest.TestCase):
    def test_the_pins_name_one_release_and_its_hashes(self):
        self.assertRegex(pins.VERSION, r"^5\.\d+\.\d+$")
        self.assertRegex(pins.SHA256, r"^[0-9a-f]{64}$")
        self.assertRegex(pins.SHA512, r"^[0-9a-f]{128}$")
        for url in pins.URLS:
            self.assertTrue(url.startswith("https://"), url)
            self.assertIn(pins.VERSION, url)
        self.assertTrue(re.search(r"caml\.inria\.fr/pub/distrib", pins.URLS[0]))
        self.assertFalse([u for u in pins.URLS if "github.com" in u])

    def test_nix_fetches_from_the_same_places(self):
        nix = open(os.path.join(ROOT, "tools", "nix", "capsules.nix")).read()
        block = nix[nix.index("ocamlTarball = "):]
        block = block[: block.index("};")]
        self.assertEqual(re.findall(r'"(https://[^"]+)"', block), list(pins.URLS))
        self.assertIn(f'sha256 = "{pins.SHA256}"', block)

    def test_each_place_is_tried_in_turn(self):
        tried = []

        def fetch(cache, name, url, want):
            tried.append(url)
            if url != pins.URLS[1]:
                raise OSError("unreachable")
            return os.path.join(cache, name)
        with mock.patch.object(source, "fetch", fetch):
            self.assertTrue(source.tarball("cache").endswith(pins.TARBALL))
        self.assertEqual(tried, list(pins.URLS[:2]))

    def test_no_place_that_answers_stops_the_build(self):
        with mock.patch.object(source, "fetch", mock.Mock(side_effect=OSError("down"))):
            with self.assertRaisesRegex(SystemExit, "no place gave"):
                source.tarball("cache")

    def test_another_sha256_is_never_taken(self):
        with tempfile.TemporaryDirectory() as d:
            with open(os.path.join(d, pins.TARBALL), "wb") as f:
                f.write(b"not the release")
            with self.assertRaisesRegex(SystemExit, "not the pinned"):
                source.tarball(d)

    def test_a_tree_is_unpacked_once_and_marked(self):
        with tempfile.TemporaryDirectory() as d:
            tar = os.path.join(d, "t.tar.gz")
            tarball(tar, [(f"{pins.NAME}/configure", b"#!/bin/sh\n"), (f"{pins.NAME}/a/b.ml", b"x")])
            root = source.unpack(tar, d)
            self.assertTrue(source.whole(root))
            with open(os.path.join(root, "a", "b.ml"), "rb") as f:
                self.assertEqual(f.read(), b"x")
            os.remove(tar)
            self.assertEqual(source.unpack(tar, d), root)

    def test_a_member_outside_the_tree_or_no_configure_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            tar = os.path.join(d, "t.tar.gz")
            tarball(tar, [(f"{pins.NAME}/../evil", b"x")])
            with self.assertRaisesRegex(SystemExit, "leaves the tree"):
                source.unpack(tar, d)
            tarball(tar, [(f"{pins.NAME}/README", b"x")])
            with self.assertRaisesRegex(SystemExit, "no configure"):
                source.unpack(tar, d)
            tarball(tar, [("other/configure", b"x")])
            with self.assertRaisesRegex(SystemExit, "not a file or directory under"):
                source.unpack(tar, d)


if __name__ == "__main__":
    unittest.main()
