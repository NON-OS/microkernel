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
"""The pin names one release of OTP 28 and its tarball on the release page
of erlang/otp; the unpack writes files and directories under the tree,
leaves out a link that stays inside it and refuses one that leaves it, or
a member whose path leaves it; the command prints the tree."""

import io
import os
import tarfile
import tempfile
import unittest
from contextlib import redirect_stdout
from unittest import mock

from nonos_erlang import __main__ as command
from nonos_erlang import source


def tarball(path, members):
    with tarfile.open(path, "w:gz") as t:
        for name, data, link in members:
            info = tarfile.TarInfo(name)
            info.mtime = 1_700_000_000
            if link is not None:
                info.type = tarfile.SYMTYPE
                info.linkname = link
                t.addfile(info)
            else:
                info.mode = 0o755 if name.endswith("otp_build") else 0o644
                info.size = len(data)
                t.addfile(info, io.BytesIO(data))


BUILD = (f"{source.NAME}/otp_build", b"#!/bin/sh\n", None)


class Pin(unittest.TestCase):
    def test_one_release_of_otp_28(self):
        self.assertRegex(source.VERSION, r"^28\.\d+(\.\d+)*$")
        self.assertEqual(source.NAME, "otp_src_" + source.VERSION)
        self.assertEqual(source.TARBALL, source.NAME + ".tar.gz")
        self.assertEqual(source.URL, "https://github.com/erlang/otp/releases/download/"
                         f"OTP-{source.VERSION}/{source.TARBALL}")
        self.assertRegex(source.SHA256, r"^[0-9a-f]{64}$")


class Unpack(unittest.TestCase):
    def unpack(self, members):
        d = tempfile.mkdtemp()
        self.addCleanup(lambda: __import__("shutil").rmtree(d))
        path = os.path.join(d, "o.tar.gz")
        tarball(path, members)
        return source.unpack(path, os.path.join(d, "out"))

    def test_files_are_written_and_the_tree_is_marked_whole(self):
        root = self.unpack([BUILD, (f"{source.NAME}/lib/a.erl", b"-module(a).\n", None)])
        with open(os.path.join(root, "lib/a.erl"), "rb") as f:
            self.assertEqual(f.read(), b"-module(a).\n")
        self.assertTrue(os.access(os.path.join(root, "otp_build"), os.X_OK))
        self.assertTrue(source.whole(root))

    def test_a_link_inside_the_tree_is_left_out(self):
        root = self.unpack([BUILD, (f"{source.NAME}/lib/b/doc/x.hrl", b"", "../include/x.hrl")])
        self.assertFalse(os.path.lexists(os.path.join(root, "lib/b/doc/x.hrl")))

    def test_a_link_out_of_the_tree_is_refused(self):
        for link in ("/etc/passwd", "../../../../x"):
            with self.subTest(link=link), self.assertRaises(SystemExit):
                self.unpack([BUILD, (f"{source.NAME}/lib/y", b"", link)])

    def test_a_path_out_of_the_tree_is_refused(self):
        for name in (f"{source.NAME}/../x", f"other/{source.NAME}/x"):
            with self.subTest(name=name), self.assertRaises(SystemExit):
                self.unpack([BUILD, (name, b"x", None)])

    def test_a_tree_with_no_otp_build_is_refused(self):
        with self.assertRaises(SystemExit):
            self.unpack([(f"{source.NAME}/README.md", b"x", None)])


class Command(unittest.TestCase):
    def test_command_prints_the_tree(self):
        with tempfile.TemporaryDirectory() as root:
            path = os.path.join(root, "o.tar.gz")
            tarball(path, [BUILD])
            out, cache = os.path.join(root, "out"), os.path.join(root, "cache")
            printed = io.StringIO()
            with mock.patch.object(source, "fetch", return_value=path) as fetched, redirect_stdout(printed):
                self.assertEqual(command.main([out, "--cache", cache]), 0)
            fetched.assert_called_once_with(cache, source.TARBALL, source.URL, source.SHA256)
            self.assertEqual(printed.getvalue(), os.path.join(os.path.abspath(out), source.NAME) + "\n")


if __name__ == "__main__":
    unittest.main()
