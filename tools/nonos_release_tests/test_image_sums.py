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

"""The image sums the seal writes beside nonos.img and nonos.iso: both files
check with sha256sum -c and b3sum -c in that directory, name each image by
its own name once, change with a changed byte, and a missing image or one
outside the directory stops the seal."""

import os
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from nonos_seal import sums  # noqa: E402


def check(tool, sums_file, cwd):
    return subprocess.run([tool, "-c", sums_file], cwd=cwd, capture_output=True, text=True)


class ImageSums(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.out = self.dir.name
        self.images = []
        for name, size in (("nonos.img", 3 << 20), ("nonos.iso", 5000)):
            path = os.path.join(self.out, name)
            with open(path, "wb") as f:
                f.write(bytes(i % 251 for i in range(size)))
            self.images.append(path)

    def tearDown(self):
        self.dir.cleanup()

    def test_both_files_check_and_name_each_image_once(self):
        sha, b3 = sums.write(self.out, *self.images)
        self.assertEqual(sha, os.path.join(self.out, "IMAGE-SHA256SUMS"))
        for tool, path in (("sha256sum", sha), ("b3sum", b3)):
            r = check(tool, os.path.basename(path), self.out)
            self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
            self.assertEqual(r.stdout.splitlines(), ["nonos.img: OK", "nonos.iso: OK"])
            with open(path) as f:
                names = [line.split("  ", 1)[1] for line in f.read().splitlines()]
            self.assertEqual(names, ["nonos.img", "nonos.iso"])

    def test_a_changed_byte_fails_both_checks(self):
        sha, b3 = sums.write(self.out, *self.images)
        with open(self.images[1], "r+b") as f:
            f.seek(4999)
            f.write(b"\xff")
        for tool, path in (("sha256sum", sha), ("b3sum", b3)):
            r = check(tool, os.path.basename(path), self.out)
            self.assertNotEqual(r.returncode, 0, tool)
            self.assertIn("nonos.iso: FAILED", r.stdout)

    def test_a_missing_or_outside_image_stops_the_seal(self):
        os.remove(self.images[1])
        with self.assertRaises(SystemExit):
            sums.write(self.out, *self.images)
        with tempfile.TemporaryDirectory() as other:
            outside = os.path.join(other, "nonos.iso")
            open(outside, "wb").close()
            with self.assertRaises(SystemExit):
                sums.write(self.out, self.images[0], outside)
        self.assertFalse(os.path.exists(os.path.join(self.out, "IMAGE-SHA256SUMS")))


if __name__ == "__main__":
    unittest.main()
