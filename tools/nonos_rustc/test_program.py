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
"""How rustc-test, one static program, names itself and finds its sysroot
on NONOS, where it has no /proc/self/exe and no dladdr to read."""

import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RUSTC = ROOT / "userland/nonos_rustc"


class StaticHost(unittest.TestCase):
    def test_the_program_falls_back_to_its_image_and_cargo_is_told_it(self):
        with tempfile.TemporaryDirectory() as out:
            exe = Path(out) / "program-test"
            subprocess.run(["rustc", "--edition", "2024", "--test", str(RUSTC / "drive/program.rs"), "-o", str(exe)],
                           cwd=ROOT, check=True, capture_output=True)
            ran = subprocess.run([str(exe)], capture_output=True, text=True)
        self.assertEqual(ran.returncode, 0, ran.stdout + ran.stderr)
        self.assertIn("test result: ok. 3 passed; 0 failed", ran.stdout)
        # Boot 027p: cargo found no path for this program, and would look
        # for CARGO by the same current_exe.
        lib = (RUSTC / "drive/cargo_lib.rs").read_text()
        self.assertIn("program::this(std::env::current_exe(), std::env::args().next().as_deref())?", lib)
        self.assertIn('("CARGO", program.display().to_string()),', lib)

    def test_patch_0008_takes_the_sysroot_given_when_dladdr_finds_none(self):
        # Boot 027p: "Failed finding sysroot: dladdr failed" with --sysroot set.
        patch = (RUSTC / "patches/0008-sysroot-of-a-static-host-from-its-argument.patch").read_text()
        self.assertIn("+        let default = filesearch::default_sysroot(explicit.as_deref());", patch)
        self.assertIn("+pub(crate) fn default_sysroot(explicit: Option<&Path>) -> PathBuf {", patch)
        fallback = patch.index("+            .or_else(|e| explicit.map(Path::to_path_buf).ok_or(e))")
        self.assertLess(patch.index("+        default_from_rustc_driver_dll()"), fallback)
        self.assertLess(fallback, patch.index('+            .expect("Failed finding sysroot")'))

    def test_rustc_test_names_the_sysroot_on_each_compile(self):
        compile_rs = (RUSTC / "drive/compile.rs").read_text()
        self.assertIn('argv.insert(1.min(argv.len()), format!("--sysroot={}", root.display()));', compile_rs)


if __name__ == "__main__":
    unittest.main()
