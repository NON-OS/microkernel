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
"""sdk.py over made zips, and the command line of agree and check."""

import contextlib
import hashlib
import io
import os
import stat
import tempfile
import unittest
import zipfile

from nonos_dart import __main__ as cli, sdk


def made_zip(path, extra=()):
    with zipfile.ZipFile(path, "w") as z:
        for name, mode, data in (("dart-sdk/version", 0o644, b"3.14.3\n"),
                                 ("dart-sdk/bin/dartaotruntime", 0o755, b"\x7fELF"), *extra):
            info = zipfile.ZipInfo(name)
            info.external_attr = mode << 16
            z.writestr(info, data)
    with open(path, "rb") as f:
        return {"sdk_zip": {"sha256": hashlib.sha256(f.read()).hexdigest()}}


class Sdk(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.out, self.zip = os.path.join(self.tmp.name, "out"), os.path.join(self.tmp.name, "sdk.zip")

    def test_the_pinned_zip_is_unpacked_with_its_modes_and_kept(self):
        pins = made_zip(self.zip)
        home = sdk.sdk(pins, self.out, self.tmp.name, self.zip)
        self.assertEqual(stat.S_IMODE(os.stat(os.path.join(home, "bin/dartaotruntime")).st_mode), 0o755)
        os.remove(self.zip)
        self.assertEqual(sdk.sdk(pins, self.out, self.tmp.name, self.zip), home)

    def test_a_zip_of_another_sha256_is_refused(self):
        pins = made_zip(self.zip)
        pins["sdk_zip"]["sha256"] = "0" * 64
        self.assertRaises(ValueError, sdk.sdk, pins, self.out, self.tmp.name, self.zip)
        self.assertFalse(os.path.exists(os.path.join(self.out, "dart-sdk")))

    def test_a_link_is_refused(self):
        pins = made_zip(self.zip, [("dart-sdk/lib", stat.S_IFLNK | 0o777, b"/etc")])
        self.assertRaises(ValueError, sdk.sdk, pins, self.out, self.tmp.name, self.zip)

    def test_a_name_outside_the_sdk_is_refused(self):
        pins = made_zip(self.zip, [("../escaped", 0o644, b"x")])
        self.assertRaises(ValueError, sdk.sdk, pins, self.out, self.tmp.name, self.zip)
        self.assertFalse(os.path.exists(os.path.join(self.tmp.name, "escaped")))

    def test_an_sdk_not_unpacked_from_the_pin_is_refused(self):
        pins = made_zip(self.zip)
        os.makedirs(os.path.join(self.out, "dart-sdk"))
        self.assertRaises(ValueError, sdk.sdk, pins, self.out, self.tmp.name, self.zip)


class CommandLine(unittest.TestCase):
    def run_cli(self, *argv):
        err = io.StringIO()
        with contextlib.redirect_stderr(err), contextlib.redirect_stdout(io.StringIO()):
            try:
                return cli.main(list(argv)), err.getvalue()
            except SystemExit as e:
                return e.code, err.getvalue()

    def test_agree_names_a_file_it_cannot_read(self):
        code, err = self.run_cli("agree", "/nonexistent/version", "/nonexistent/rt", "/nonexistent/S")
        self.assertEqual(code, 1)
        self.assertIn("nonos_dart: agree:", err)

    def test_agree_names_a_version_that_is_not_text(self):
        with tempfile.NamedTemporaryFile() as f:
            f.write(b"\xff\xfe")
            f.flush()
            code, err = self.run_cli("agree", f.name, f.name, f.name)
        self.assertEqual(code, 1)
        self.assertIn("nonos_dart: agree:", err)

    def test_check_takes_one_tree(self):
        self.assertEqual(self.run_cli("check", "a", "b")[0], 2)


if __name__ == "__main__":
    unittest.main()
