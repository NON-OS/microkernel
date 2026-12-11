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
"""The pins name one Lua version, its source and its test suite, on
www.lua.org; a cached tarball whose sha256 is not the pinned one is
refused before anything is unpacked; each tarball unpacks into its own
directory and is found there again; the suite table carries every plain
file of a directory byte for byte, and no directory or link."""

import os
import re
import tarfile
import tempfile
import unittest
from unittest import mock

from nonos_lua import embed, pins, source
from nonos_zig.test_zig import tarball


class Pins(unittest.TestCase):
    def test_one_version_two_tarballs(self):
        self.assertRegex(pins.VERSION, r"^5\.[45]\.\d+$")
        self.assertEqual(pins.URL, f"https://www.lua.org/ftp/lua-{pins.VERSION}.tar.gz")
        self.assertEqual(pins.TESTS_URL, f"https://www.lua.org/tests/lua-{pins.VERSION}-tests.tar.gz")
        for sha in (pins.SHA256, pins.TESTS_SHA256):
            self.assertRegex(sha, r"^[0-9a-f]{64}$")
        self.assertNotEqual(pins.SHA256, pins.TESTS_SHA256)


class Fetch(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.root = self.dir.name
        self.cache = os.path.join(self.root, "cache")
        self.out = os.path.join(self.root, "out")
        os.makedirs(self.cache)

    def tearDown(self):
        self.dir.cleanup()

    def test_source_and_tests_each_in_their_directory(self):
        src = os.path.join(self.cache, pins.TARBALL)
        tst = os.path.join(self.cache, pins.TESTS_TARBALL)
        tarball(src, [(f"{pins.NAME}/src/lua.h", b"/* */", tarfile.REGTYPE)])
        tarball(tst, [(f"{pins.TESTS_NAME}/all.lua", b"print(1)", tarfile.REGTYPE)])
        with mock.patch.object(source, "fetch", side_effect=[src, tst, src]) as fetched:
            got = source.source(self.out, self.cache)
            suite = source.tests(self.out, self.cache)
            again = source.source(self.out, self.cache)
        fetched.assert_any_call(self.cache, pins.TARBALL, pins.URL, pins.SHA256)
        fetched.assert_any_call(self.cache, pins.TESTS_TARBALL, pins.TESTS_URL, pins.TESTS_SHA256)
        self.assertEqual(got, os.path.join(self.out, pins.NAME, "src"))
        self.assertEqual(got, again)
        self.assertEqual(suite, os.path.join(self.out, pins.TESTS_NAME))
        self.assertTrue(os.path.isfile(os.path.join(suite, "all.lua")))

    def test_refuses_the_suite_under_the_source_name(self):
        path = os.path.join(self.cache, pins.TESTS_TARBALL)
        tarball(path, [(f"{pins.NAME}/all.lua", b"x", tarfile.REGTYPE)])
        with mock.patch.object(source, "fetch", return_value=path), self.assertRaises(SystemExit):
            source.tests(self.out, self.cache)

    def test_refuses_wrong_sha(self):
        for name, get in ((pins.TARBALL, source.source), (pins.TESTS_TARBALL, source.tests)):
            with open(os.path.join(self.cache, name), "wb") as f:
                f.write(b"not the release")
            with mock.patch.object(source, "unpack") as unpacked, self.assertRaises(SystemExit):
                get(self.out, self.cache)
            unpacked.assert_not_called()


class Embed(unittest.TestCase):
    def test_every_plain_file_byte_for_byte(self):
        with tempfile.TemporaryDirectory() as d:
            files = {"b.lua": b'print("\\x00")\n', "a.lua": bytes(range(256)), "cases.txt": b"run a.lua"}
            for name, data in files.items():
                with open(os.path.join(d, name), "wb") as f:
                    f.write(data)
            os.mkdir(os.path.join(d, "libs"))
            os.symlink("/etc/passwd", os.path.join(d, "link.lua"))
            self.assertEqual(embed.names(d), ["a.lua", "b.lua", "cases.txt"])
            text = embed.table(d)
        arrays = re.findall(r"static const unsigned char f(\d+)\[\] = \{([^}]*)\};", text)
        got = [bytes(int(b) for b in body.replace("\n", "").replace("\t", "").split(",") if b) for _, body in arrays]
        self.assertEqual(got, [files[n] + b"\0" for n in ("a.lua", "b.lua", "cases.txt")])
        self.assertIn('{"a.lua", f0, 256},', text)
        self.assertIn(f'{{"b.lua", f1, {len(files["b.lua"])}}},', text)
        self.assertIn('{"cases.txt", f2, 9},', text)
        self.assertNotIn("link", text)
        self.assertNotIn("libs", text)
        self.assertTrue(text.rstrip().endswith("{0, 0, 0},\n};"))

    def test_refuses_an_empty_directory_and_an_odd_name(self):
        with tempfile.TemporaryDirectory() as d:
            with self.assertRaises(SystemExit):
                embed.names(d)
            open(os.path.join(d, 'a".lua'), "w").close()
            with self.assertRaises(SystemExit):
                embed.names(d)


if __name__ == "__main__":
    unittest.main()
