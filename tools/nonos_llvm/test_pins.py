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
"""pins.py against the other places that name the same files: the LLVM
tarball of userland/nonos_libcxx/build.sh and tools/nix/capsules.nix, the
LLVM release of tools/nix/pins.nix, the SQLite amalgamation of the nix
derivation of cc-test, and the patch series of userland/nonos_llvm."""

import re
import unittest
from pathlib import Path

from nonos_llvm import pins

ROOT = Path(__file__).resolve().parents[2]


class Pins(unittest.TestCase):
    def test_the_libcxx_build_checks_the_same_tarball(self):
        text = (ROOT / "userland/nonos_libcxx/build.sh").read_text()
        self.assertIn(f"V={pins.LLVM_VERSION}\n", text)
        self.assertIn(f"TAR_SUM={pins.LLVM_SHA256}\n", text)

    def test_nix_fetches_the_pinned_files(self):
        text = (ROOT / "tools/nix/capsules.nix").read_text()
        for url, sha in ((pins.LLVM_URL, pins.LLVM_SHA256), (pins.SQLITE_URL, pins.SQLITE_SHA256),
                         (pins.SQLITE_SRC_URL, pins.SQLITE_SRC_SHA256), (pins.TCL_URL, pins.TCL_SHA256)):
            m = re.search(re.escape(f'url = "{url}";') + r'\s*sha256 = "([0-9a-f]{64})";', text)
            self.assertIsNotNone(m, url)
            self.assertEqual(m.group(1), sha)

    def test_zlib_is_the_release_the_cpython_build_checks(self):
        text = (ROOT / "userland/nonos_cpython/build.sh").read_text()
        self.assertIn(f"ZLIB={pins.ZLIB_VERSION}\n", text)
        self.assertIn(f"ZLIB_SHA={pins.ZLIB_SHA256}\n", text)

    def test_the_release_is_the_major_of_the_flake_toolchain(self):
        text = (ROOT / "tools/nix/pins.nix").read_text()
        major = pins.LLVM_VERSION.split(".")[0]
        self.assertRegex(text, rf"llvm = pkgs\.llvmPackages_{major};")

    def test_digests_are_lowercase_sha256(self):
        for d in (pins.LLVM_SHA256, pins.SQLITE_SHA256, pins.SQLITE_SHA3_256, pins.SQLITE_SRC_SHA256,
                  pins.SQLITE_SRC_SHA3_256, pins.TCL_SHA256, pins.ZLIB_SHA256):
            self.assertRegex(d, r"^[0-9a-f]{64}$")

    def test_the_patches_name_files_of_the_kept_trees(self):
        patches = sorted((ROOT / "userland/nonos_llvm/patches").glob("*.patch"))
        self.assertTrue(patches)
        for p in patches:
            for name in re.findall(r"^\+\+\+ b/(\S+)$", p.read_text(), re.M):
                self.assertTrue(any(name.startswith(t + "/") for t in pins.LLVM_TREES), name)
                self.assertFalse(any(name.startswith(s + "/") for s in pins.LLVM_SKIP), name)


if __name__ == "__main__":
    unittest.main()
