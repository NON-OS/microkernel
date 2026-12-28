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
import unittest.mock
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

    def test_a_resume_after_the_end_says_the_summary_the_mark_keeps(self):
        import importlib.util
        with tempfile.TemporaryDirectory() as d:
            with unittest.mock.patch.dict(os.environ, {"NONOS_REGRTEST_DIR": d}):
                spec = importlib.util.spec_from_file_location("nonos_regrtest_kept", RUNNER)
                runner = importlib.util.module_from_spec(spec)
                spec.loader.exec_module(runner)
            line = "SUMMARY modules 3 pass 2 fail 1 crash 0 skip 0 other 0"
            Path(d, "regrtest.done").write_text(line + "\n")
            self.assertEqual(runner.kept_summary(), line)
            Path(d, "regrtest.done").write_text("")
            self.assertEqual(runner.kept_summary(), "SUMMARY already complete in this boot")


if __name__ == "__main__":
    unittest.main()
