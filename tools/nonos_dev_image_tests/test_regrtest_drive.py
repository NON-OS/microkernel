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
"""The test suite of CPython rides the packages drive, not the store: the
cpython_tests group of the store carries the runner and its .pth alone, and
the runner, with no drive, says where the suite should be and stops before
it writes anything."""

import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
RUNNER = ROOT / "userland/nonos_cpython/nonos_regrtest.py"


class RegrtestDrive(unittest.TestCase):
    def test_the_store_group_holds_no_zip_of_the_suite(self):
        group = json.loads((ROOT / "tools/nix/store.json").read_text())["cpython_tests"]
        self.assertEqual(sorted(e["path"] for e in group),
                         ["/usr/lib/nonos_regrtest.py", "/usr/lib/python3.14/site-packages/nonos-regrtest.pth"])

    def test_the_runner_reads_the_suite_from_the_drive(self):
        self.assertIn('"/pkg/python/python%d%d-tests.zip"', RUNNER.read_text())

    def test_with_no_drive_the_runner_says_so_and_writes_nothing(self):
        with tempfile.TemporaryDirectory() as d:
            env = dict(os.environ, NONOS_REGRTEST_ZIP=os.path.join(d, "none.zip"), NONOS_REGRTEST_DIR=d)
            r = subprocess.run([sys.executable, "-I", str(RUNNER)], env=env, capture_output=True,
                               text=True, timeout=60)
            self.assertEqual(r.returncode, 1)
            self.assertIn(f"no suite at {d}/none.zip: boot with the packages drive", r.stderr)
            self.assertEqual(os.listdir(d), [])


if __name__ == "__main__":
    unittest.main()
