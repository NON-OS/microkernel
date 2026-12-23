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

"""Each lane of the self-test has a make target of its own that runs that
lane alone (mk/top/dev.mk), so a runner gives each lane a slot. Read from
make itself with -n, so a lane added to the plan without a target fails here."""

import os
import shutil
import subprocess
import sys
import unittest
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

from nonos_selftest import boots  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent.parent


@unittest.skipUnless(shutil.which("make"), "no make on this host")
class LaneTargets(unittest.TestCase):
    def test_every_lane_has_a_target_that_runs_it_alone(self):
        for name in boots.NAMES:
            # NEED stands in for tools/nonos-need, which each target asks first.
            out = subprocess.run(["make", "-n", "-f", "mk/top/dev.mk", "NIX=nix", "NEED=need", f"selftest-{name}"],
                                 cwd=ROOT, capture_output=True, text=True, check=True).stdout
            self.assertEqual(out.split(), ["need", "selftest", "nix", "develop", "--command", "python3",
                                           "tools/nonos-selftest", "--only", name], out)


if __name__ == "__main__":
    unittest.main()
