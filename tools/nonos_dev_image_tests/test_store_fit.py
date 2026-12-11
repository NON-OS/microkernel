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
"""The seal judges the store bound once the capsules and the Linux
programs are built, before the enrollment and the kernel: a store over
96 MiB stops it with its largest entry named, a file the seal writes later
counts as nothing, and a store inside the bound goes on."""

import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))

from nonos_seal import media, store_fit  # noqa: E402

MB = 1024 * 1024


def sparse(path, size):
    with open(path, "wb") as f:
        f.truncate(size)
    return str(path)


class StoreFit(unittest.TestCase):
    def run_with(self, sizes):
        with tempfile.TemporaryDirectory() as d:
            words = []
            for name, size in sizes.items():
                path = sparse(Path(d) / name, size) if size is not None else os.path.join(d, name)
                words += ["--entry", f"/{name}={path}"]
            with mock.patch.object(media, "store_entries", return_value=words):
                store_fit.store_fits({}, "/caps", "/linux", [], set(), d)

    def test_a_store_over_its_bound_stops_the_seal_with_the_largest_named(self):
        with self.assertRaisesRegex(SystemExit, r"over 100663296.*largest is /pip.whl"):
            self.run_with({"python314.zip": 60 * MB, "pip.whl": 70 * MB, "later.manifest.bin": None})

    def test_a_store_inside_its_bound_goes_on(self):
        self.run_with({"python314.zip": 60 * MB, "later.manifest.bin": None})


if __name__ == "__main__":
    unittest.main()
