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
"""The unzip of the browser fetch on archives built here: every member keeps
the mode its archive records, so a helper a browser starts stays
executable, and a member named outside the directory stops the whole
extract before any file is written.

    python3 -m unittest benchmarks/browser/test_unzip.py"""

import os
import stat
import sys
import tempfile
import unittest
import zipfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import unzip  # noqa: E402


def archive(path, members):
    """A zip of (name, mode) members, the mode recorded as a Unix zip does."""
    with zipfile.ZipFile(path, "w") as z:
        for name, mode in members:
            info = zipfile.ZipInfo(name)
            info.external_attr = (stat.S_IFREG | mode) << 16
            z.writestr(info, b"x")


class Unzip(unittest.TestCase):
    def test_every_helper_keeps_its_mode(self):
        with tempfile.TemporaryDirectory() as d:
            zp = os.path.join(d, "c.zip")
            archive(zp, [("chrome-linux64/chrome", 0o755), ("chrome-linux64/chrome_crashpad_handler", 0o755),
                         ("chrome-linux64/resources.pak", 0o644)])
            unzip.extract(zp, os.path.join(d, "out"))
            mode = lambda n: stat.S_IMODE(os.stat(os.path.join(d, "out", "chrome-linux64", n)).st_mode)
            self.assertEqual(mode("chrome_crashpad_handler"), 0o755)
            self.assertEqual(mode("chrome"), 0o755)
            self.assertEqual(mode("resources.pak"), 0o644)

    def test_a_path_outside_its_directory_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            zp = os.path.join(d, "bad.zip")
            archive(zp, [("ok", 0o644), ("../escaped", 0o644)])
            with self.assertRaises(ValueError):
                unzip.extract(zp, os.path.join(d, "out"))
            self.assertFalse(os.path.exists(os.path.join(d, "escaped")))
            self.assertFalse(os.path.exists(os.path.join(d, "out", "ok")))


if __name__ == "__main__":
    unittest.main()
