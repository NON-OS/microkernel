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
"""The pin names one release of the 5.42 series and its tarball on
www.cpan.org, and the command prints the tree of the fetched tarball
(test_unpack.py holds the unpack)."""

import io
import os
import tarfile
import tempfile
import unittest
from contextlib import redirect_stdout
from unittest import mock

from nonos_perl import __main__ as command
from nonos_perl import source


def tarball(path, members):
    with tarfile.open(path, "w:xz") as t:
        for name, data, kind in members:
            info = tarfile.TarInfo(name)
            info.type = kind
            info.mode = 0o755 if name.endswith("Configure") else 0o644
            info.mtime = 1_700_000_000
            if kind == tarfile.SYMTYPE:
                info.linkname = "/etc/passwd"
                t.addfile(info)
            else:
                info.size = len(data)
                t.addfile(info, io.BytesIO(data))


class Pin(unittest.TestCase):
    def test_one_release_of_the_series(self):
        self.assertRegex(source.VERSION, r"^5\.42\.\d+$")
        self.assertEqual(source.NAME, "perl-" + source.VERSION)
        self.assertEqual(source.TARBALL, source.NAME + ".tar.xz")
        self.assertEqual(source.URL, f"https://www.cpan.org/src/5.0/{source.TARBALL}")
        self.assertRegex(source.SHA256, r"^[0-9a-f]{64}$")


class Command(unittest.TestCase):
    def test_command_prints_the_tree(self):
        with tempfile.TemporaryDirectory() as root:
            path = os.path.join(root, "p.tar.xz")
            tarball(path, [(f"{source.NAME}/Configure", b"#!/bin/sh\n", tarfile.REGTYPE)])
            out, cache = os.path.join(root, "out"), os.path.join(root, "cache")
            printed = io.StringIO()
            with mock.patch.object(source, "fetch", return_value=path) as fetched, redirect_stdout(printed):
                self.assertEqual(command.main([out, "--cache", cache]), 0)
            fetched.assert_called_once_with(cache, source.TARBALL, source.URL, source.SHA256)
            self.assertEqual(printed.getvalue(), os.path.join(os.path.abspath(out), source.NAME) + "\n")


if __name__ == "__main__":
    unittest.main()
