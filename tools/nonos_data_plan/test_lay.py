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
"""Imports on a data disk start on a filesystem block, and each lands
byte for byte, whether the kernel shares its blocks, copies them, or
refuses copy_file_range and plain reads are used."""

import os
import struct
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

from . import lay as laying
from .image import ALIGN, PLAN_LBA, SECTOR

HERE = os.path.dirname(os.path.abspath(__file__))
TOOL = os.path.join(os.path.dirname(HERE), "nonos-data-plan.py")


def imports(image):
    with open(image, "rb") as img:
        img.seek(PLAN_LBA * SECTOR)
        sector = img.read(SECTOR)
    count = struct.unpack_from("<Q", sector, 24)[0]
    return [struct.unpack_from("<2Q", sector, 32 + 16 * i) for i in range(count)]


class Lay(unittest.TestCase):
    def test_each_import_starts_on_a_block_and_lands_whole(self):
        with tempfile.TemporaryDirectory() as d:
            files = []
            for i, n in enumerate((1000, 5000, 4096 * 3 + 7)):
                path = os.path.join(d, f"m{i}.gguf")
                with open(path, "wb") as f:
                    f.write(os.urandom(n))
                files.append(path)
            image = os.path.join(d, "data.img")
            open(image, "wb").close()
            argv = [sys.executable, TOOL, image, "--volume-sectors", "1001"]
            subprocess.run(argv + [x for p in files for x in ("--import", p)], check=True,
                           capture_output=True)
            found = imports(image)
            self.assertEqual([size for _, size in found], [os.path.getsize(p) for p in files])
            with open(image, "rb") as img:
                for path, (lba, size) in zip(files, found):
                    self.assertEqual(lba % ALIGN, 0, path)
                    img.seek(lba * SECTOR)
                    with open(path, "rb") as source:
                        self.assertEqual(img.read(size), source.read())

    def test_a_refused_copy_file_range_falls_back_to_reads(self):
        with tempfile.TemporaryDirectory() as d:
            src, image = os.path.join(d, "m.gguf"), os.path.join(d, "data.img")
            data = os.urandom(3 * (1 << 20) + 11)
            with open(src, "wb") as f:
                f.write(data)
            with open(image, "wb") as f:
                f.write(b"\xaa" * 16)
            refused = mock.patch.object(laying.os, "copy_file_range", create=True,
                                        side_effect=OSError(18, "cross-device copy"))
            with refused, open(image, "r+b") as img:
                laying.lay(img, src, 8, len(data))
            with open(image, "rb") as img:
                self.assertEqual(img.read(16), b"\xaa" * 16)
                img.seek(8 * SECTOR)
                self.assertEqual(img.read(), data)


if __name__ == "__main__":
    unittest.main()
