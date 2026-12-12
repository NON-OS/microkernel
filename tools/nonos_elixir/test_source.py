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
"""pins.py and source.py: the pin names one Elixir release for OTP 28 and
the places of its tag archive, the gentoo copy first; Nix fetches from the
same places in the same order; each place is tried in turn, a place that
gives other bytes stops the fetch, and the unpack writes files and
directories under the tree alone, refusing a link, a member that leaves
it, or a tree of another release; the command prints the tree."""

import io
import os
import re
import tarfile
import tempfile
import unittest
from contextlib import redirect_stdout
from unittest import mock

from nonos_elixir import __main__ as command
from nonos_elixir import pins, source

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def tarball(path, members):
    with tarfile.open(path, "w:gz") as t:
        for name, data, link in members:
            info = tarfile.TarInfo(name)
            if link is not None:
                info.type = tarfile.SYMTYPE
                info.linkname = link
                t.addfile(info)
                continue
            info.size = len(data)
            t.addfile(info, io.BytesIO(data))


GOOD = [(f"{pins.NAME}/VERSION", pins.VERSION.encode() + b"\n", None),
        (f"{pins.NAME}/lib/elixir/lib/kernel.ex", b"defmodule Kernel do end\n", None)]


class Source(unittest.TestCase):
    def test_the_pin_names_one_release_and_its_places(self):
        self.assertRegex(pins.VERSION, r"^1\.\d+\.\d+$")
        self.assertRegex(pins.SHA256, r"^[0-9a-f]{64}$")
        self.assertEqual(pins.OTP, "28")
        self.assertIn("distfiles.gentoo.org", pins.URLS[0])
        self.assertTrue(pins.URLS[1].startswith("https://github.com/elixir-lang/elixir/archive/refs/tags/v"))
        for url in pins.URLS:
            self.assertTrue(url.startswith("https://"), url)
            self.assertIn(pins.VERSION, url)

    def test_nix_fetches_from_the_same_places_in_the_same_order(self):
        nix = open(os.path.join(ROOT, "tools", "nix", "beam-test.nix")).read()
        block = nix[nix.index("elixirTarball = "):]
        block = block[: block.index("};")]
        self.assertEqual(re.findall(r'"(https://[^"]+)"', block), list(pins.URLS))
        self.assertIn(f'sha256 = "{pins.SHA256}"', block)

    def test_each_place_is_tried_in_turn_and_other_bytes_stop_the_fetch(self):
        tried = []

        def fetch(cache, name, url, want):
            tried.append(url)
            if url == pins.URLS[0]:
                raise OSError("refused")
            return os.path.join(cache, name)

        with tempfile.TemporaryDirectory() as d, mock.patch.object(source, "fetch", fetch):
            self.assertEqual(source.tarball(d), os.path.join(d, pins.TARBALL))
        self.assertEqual(tried, list(pins.URLS))

        def other(cache, name, url, want):
            raise SystemExit(f"{name}: sha256 0, not the pinned {want}")

        with tempfile.TemporaryDirectory() as d, mock.patch.object(source, "fetch", other):
            with self.assertRaises(SystemExit):
                source.tarball(d)

    def test_the_unpack_writes_the_tree_once(self):
        with tempfile.TemporaryDirectory() as d:
            tarball(os.path.join(d, "t.tar.gz"), GOOD)
            root = source.unpack(os.path.join(d, "t.tar.gz"), os.path.join(d, "out"))
            self.assertTrue(source.whole(root))
            os.remove(os.path.join(d, "t.tar.gz"))
            self.assertEqual(source.unpack(os.path.join(d, "t.tar.gz"), os.path.join(d, "out")), root)

    def test_a_link_a_way_out_or_another_release_is_refused(self):
        for members in (GOOD + [(f"{pins.NAME}/bin/l", None, "elixir")],
                        GOOD + [(f"{pins.NAME}/../x", b"x", None)],
                        [(f"{pins.NAME}/VERSION", b"1.19.0\n", None)],
                        [("other/VERSION", pins.VERSION.encode(), None)]):
            with self.subTest(members=[m[0] for m in members]), tempfile.TemporaryDirectory() as d:
                tarball(os.path.join(d, "t.tar.gz"), members)
                with self.assertRaises(SystemExit):
                    source.unpack(os.path.join(d, "t.tar.gz"), os.path.join(d, "out"))
                self.assertFalse(os.path.exists(os.path.join(d, "out", pins.NAME)))

    def test_the_command_prints_the_tree(self):
        with tempfile.TemporaryDirectory() as d, mock.patch.object(source, "source", lambda out, cache: out):
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(command.main([os.path.join(d, "t"), "--cache", d]), 0)
            self.assertEqual(out.getvalue().strip(), os.path.abspath(os.path.join(d, "t")))


if __name__ == "__main__":
    unittest.main()
