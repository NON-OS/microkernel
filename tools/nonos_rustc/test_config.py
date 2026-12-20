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
"""The flag rustc-test adds to a command naming the NONOS user target
(drive/config.rs): rustc loads a target spec from a file only under
-Zunstable-options, which cargo never gives."""

import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DRIVE = ROOT / "userland/nonos_rustc/drive"


class SpecFlag(unittest.TestCase):
    def test_only_a_command_naming_the_nonos_target_gets_the_flag(self):
        with tempfile.TemporaryDirectory() as out:
            exe = Path(out) / "config-test"
            subprocess.run(["rustc", "--edition", "2024", "--test", str(DRIVE / "config.rs"), "-o", str(exe)],
                           cwd=ROOT, check=True, capture_output=True)
            ran = subprocess.run([str(exe)], capture_output=True, text=True)
        self.assertEqual(ran.returncode, 0, ran.stdout + ran.stderr)
        self.assertIn("test result: ok. 7 passed; 0 failed", ran.stdout)


if __name__ == "__main__":
    unittest.main()
