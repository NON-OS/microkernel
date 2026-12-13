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
"""held.py over made packages: held by size, sha256 and sha512 before
unpacking, and unpacked with no link and no name outside."""

import base64
import hashlib
import os
import stat
import tempfile
import unittest
import zipfile

from nonos_dotnet import held


def made(path, extra=()):
    with zipfile.ZipFile(path, "w") as z:
        z.writestr("tools/ilc", b"\x7fELF")
        z.writestr("pkg.nuspec", b"<package/>")
        for info, data in extra:
            z.writestr(info, data)
    with open(path, "rb") as f:
        data = f.read()
    return {"url": "https://api.nuget.org/v3-flatcontainer/p/1.0.0/p.1.0.0.nupkg", "size": len(data),
            "sha256": hashlib.sha256(data).hexdigest(),
            "sha512": base64.b64encode(hashlib.sha512(data).digest()).decode()}


class Held(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.root = self.dir.name
        self.nupkg = os.path.join(self.root, "p.nupkg")

    def tearDown(self):
        self.dir.cleanup()

    def test_the_pinned_package_is_unpacked_and_kept(self):
        pin = made(self.nupkg)
        out = os.path.join(self.root, "out")
        self.assertEqual(held.package(pin, out, self.root, self.nupkg), out)
        self.assertEqual(open(os.path.join(out, "tools", "ilc"), "rb").read(), b"\x7fELF")
        self.assertEqual(stat.S_IMODE(os.stat(os.path.join(out, "tools", "ilc")).st_mode), 0o644)
        os.remove(self.nupkg)
        self.assertEqual(held.package(pin, out, self.root, self.nupkg), out)

    def test_a_package_of_another_sha256_is_refused(self):
        pin = dict(made(self.nupkg), sha256="0" * 64)
        with self.assertRaisesRegex(ValueError, "sha256"):
            held.package(pin, os.path.join(self.root, "out"), self.root, self.nupkg)
        self.assertFalse(os.path.exists(os.path.join(self.root, "out")))

    def test_a_package_of_another_sha512_is_refused(self):
        pin = dict(made(self.nupkg), sha512="A" * 86 + "==")
        self.assertEqual(held.problems(pin, self.nupkg), ["sha512 not the one NuGet publishes"])

    def test_a_package_of_another_size_is_refused(self):
        pin = made(self.nupkg)
        pin["size"] += 1
        self.assertEqual(held.problems(pin, self.nupkg), [f"size {pin['size'] - 1}, pinned {pin['size']}"])

    def test_a_link_is_refused(self):
        info = zipfile.ZipInfo("tools/link")
        info.external_attr = (stat.S_IFLNK | 0o777) << 16
        pin = made(self.nupkg, [(info, "/etc/passwd")])
        with self.assertRaisesRegex(ValueError, "a link"):
            held.package(pin, os.path.join(self.root, "out"), self.root, self.nupkg)

    def test_a_name_outside_the_package_is_refused(self):
        pin = made(self.nupkg, [(zipfile.ZipInfo("../escape"), b"x")])
        with self.assertRaisesRegex(ValueError, "outside"):
            held.package(pin, os.path.join(self.root, "out"), self.root, self.nupkg)
        self.assertFalse(os.path.exists(os.path.join(self.root, "escape")))

    def test_a_directory_not_unpacked_from_the_pin_is_refused(self):
        pin = made(self.nupkg)
        os.makedirs(os.path.join(self.root, "out"))
        with self.assertRaisesRegex(ValueError, "not unpacked"):
            held.package(pin, os.path.join(self.root, "out"), self.root, self.nupkg)

    def test_a_fetched_package_of_other_bytes_is_deleted(self):
        pin = made(self.nupkg)
        pin["url"] = "file://" + self.nupkg
        pin["sha256"] = "0" * 64
        work = os.path.join(self.root, "work")
        with self.assertRaises(ValueError):
            held.held_package(pin, work)
        self.assertEqual(os.listdir(work), [])


if __name__ == "__main__":
    unittest.main()
