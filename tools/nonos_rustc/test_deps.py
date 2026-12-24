# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The rlib host.sh hands rustc-test for a dependency of cargo (deps.py):
the one libcargo.rlib names by its file hash, however many builds of the
crate the target directory holds; none or two named is refused."""

import subprocess
import tempfile
import unittest
from pathlib import Path

from nonos_rustc import deps

ROOT = Path(__file__).resolve().parents[2]


class Deps(unittest.TestCase):
    def tree(self, d, names, lib):
        for n in names:
            (d / n).write_bytes(b"rlib")
        (d / "libcargo.rlib").write_bytes(lib)
        return d / "libcargo.rlib"

    def test_the_rlib_libcargo_names_is_picked_of_two(self):
        with tempfile.TemporaryDirectory() as t:
            d = Path(t)
            lib = self.tree(d, ["libflate2-00aa.rlib", "libflate2-12c2.rlib"], b"\0flate2\0-12c2\0")
            self.assertEqual(deps.pick(d, lib, "flate2"), str(d / "libflate2-12c2.rlib"))
            # Sorted first is not the pick: the other order names the first.
            lib.write_bytes(b"\0flate2\0-00aa\0")
            self.assertEqual(deps.pick(d, lib, "flate2"), str(d / "libflate2-00aa.rlib"))

    def test_a_crate_whose_name_prefixes_another_is_not_taken(self):
        with tempfile.TemporaryDirectory() as t:
            d = Path(t)
            lib = self.tree(d, ["libcargo_util-77.rlib", "libcargo_util_schemas-88.rlib"], b"-77 -88")
            self.assertEqual(deps.pick(d, lib, "cargo_util"), str(d / "libcargo_util-77.rlib"))

    def test_none_or_two_named_is_refused(self):
        with tempfile.TemporaryDirectory() as t:
            d = Path(t)
            lib = self.tree(d, ["libflate2-00aa.rlib", "libflate2-12c2.rlib"], b"-ffff")
            with self.assertRaisesRegex(SystemExit, "names 0 of the flate2 rlibs"):
                deps.pick(d, lib, "flate2")
            lib.write_bytes(b"-00aa -12c2")
            with self.assertRaisesRegex(SystemExit, "names 2 of the flate2 rlibs"):
                deps.pick(d, lib, "flate2")

    def test_the_command_prints_the_pick(self):
        with tempfile.TemporaryDirectory() as t:
            d = Path(t)
            lib = self.tree(d, ["libflate2-00aa.rlib", "libflate2-12c2.rlib"], b"-12c2")
            ran = subprocess.run(["python3", "-m", "nonos_rustc", "dep", str(d), str(lib), "flate2"],
                                 cwd=ROOT / "tools", capture_output=True, text=True, check=True)
            self.assertEqual(ran.stdout, f"{d / 'libflate2-12c2.rlib'}\n")

    def test_host_sh_hands_each_extern_its_pick(self):
        text = (ROOT / "userland/nonos_rustc/test/host.sh").read_text()
        self.assertIn('UTIL="$(py nonos_rustc dep "$DEPS" "$LIB" cargo_util)"\n', text)
        self.assertIn('GZ="$(py nonos_rustc dep "$DEPS" "$LIB" flate2)"\n', text)
        self.assertIn('--extern cargo="$LIB" --extern cargo_util="$UTIL" --extern flate2="$GZ"', text)
        self.assertNotIn("libflate2-*", text)


if __name__ == "__main__":
    unittest.main()
