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
"""userland/capsule_std_tests/run.sh puts nonos.toml back on every way out:
a failed build, a boot with no result, and a TERM while the build runs.
The script runs for real in a scratch tree whose nonos-dev-image and nix
are stand-ins, so nothing is built and the nonos.toml of the checkout is never
touched."""

import os
import shutil
import signal
import subprocess
import tempfile
import time
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
TOML = "[store]\nlinux = true\nmedia = true\n"


class RunRestores(unittest.TestCase):
    def tree(self, image_body):
        d = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, d)
        (d / "userland/capsule_std_tests").mkdir(parents=True)
        shutil.copy(ROOT / "userland/capsule_std_tests/run.sh", d / "userland/capsule_std_tests/run.sh")
        (d / "tools").mkdir()
        (d / "tools/nonos-dev-image").write_text(image_body)
        (d / "bin").mkdir()
        nix = d / "bin/nix"
        nix.write_text("#!/bin/sh\nexit 1\n")
        nix.chmod(0o755)
        (d / "nonos.toml").write_text(TOML)
        env = dict(os.environ, PATH=f"{d / 'bin'}:{os.environ['PATH']}")
        return d, env

    def test_a_failed_build_puts_it_back(self):
        d, env = self.tree("import sys\nsys.exit(1)\n")
        r = subprocess.run(["bash", "userland/capsule_std_tests/run.sh"], cwd=d, env=env, capture_output=True)
        self.assertNotEqual(r.returncode, 0)
        self.assertEqual((d / "nonos.toml").read_text(), TOML)

    def test_a_boot_with_no_result_puts_it_back(self):
        d, env = self.tree("pass\n")
        r = subprocess.run(["bash", "userland/capsule_std_tests/run.sh"], cwd=d, env=env, capture_output=True)
        self.assertNotEqual(r.returncode, 0, r.stderr)
        self.assertEqual((d / "nonos.toml").read_text(), TOML)

    def test_a_term_during_the_build_puts_it_back(self):
        d, env = self.tree("import time\ntime.sleep(30)\n")
        p = subprocess.Popen(["bash", "userland/capsule_std_tests/run.sh"], cwd=d, env=env,
                             stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
        for _ in range(100):
            if "std_tests = true" in (d / "nonos.toml").read_text():
                break
            time.sleep(0.05)
        self.assertIn("std_tests = true", (d / "nonos.toml").read_text(), "the run had changed it")
        os.killpg(p.pid, signal.SIGTERM)
        self.assertEqual(p.wait(timeout=10), 143)
        self.assertEqual((d / "nonos.toml").read_text(), TOML)


if __name__ == "__main__":
    unittest.main()
