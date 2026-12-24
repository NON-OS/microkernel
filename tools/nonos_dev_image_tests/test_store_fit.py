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

import contextlib
import io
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
    Path(path).parent.mkdir(parents=True, exist_ok=True)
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
        with self.assertRaisesRegex(SystemExit, r"over 100663296.*largest: /pip.whl"):
            self.run_with({"python314.zip": 60 * MB, "pip.whl": 70 * MB, "later.manifest.bin": None})

    def test_a_store_inside_its_bound_goes_on_and_says_the_room_left(self):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            self.run_with({"python314.zip": 60 * MB, "later.manifest.bin": None})
        self.assertIn(f"the store loads {60 * MB} of 100663296 bytes, {36 * MB} left", out.getvalue())

    def test_a_pack_for_the_tools_region_is_not_loaded(self):
        self.run_with({"python314.zip": 60 * MB, "toolchains/r-test/r-test.pack": 40 * MB})


if __name__ == "__main__":
    unittest.main()
