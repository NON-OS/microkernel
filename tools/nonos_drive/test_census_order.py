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

"""The census row with no IOMMU, its steps taken by the step runner while
a machine prints its census the way the census says it: every row, then
the cpu line, then the summary, all in one telling (boot_census/run.rs
say). A step that waits after the summary for a row printed before it
never sees that row."""

import re
import sys
import tempfile
import threading
import time
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "userland/capsule_install/e2e"))

from nonos_drive import step  # noqa: E402
from nonos_drive.test_steps_files import steps  # noqa: E402

STEPS = ROOT / "userland/hwreport_proofs/boot/census-no-iommu.steps"
SAID = (
    "[CENSUS] taken 812 ms after init's spawns\n",
    "[CENSUS] keyboard up expected=1 up=1\n",
    "[CENSUS] pointer up expected=1 up=1\n",
    "[CENSUS] usb held expected=0 up=0 why=no IOMMU, only one storage and one display controller may use DMA\n",
    "[CENSUS] cpu up expected=1 up=1\n",
    "[CENSUS] summary up=8 absent=2 held=1 missing=0 verdict=green\n",
)


class Q:
    def cmd(self, *a, **k):
        return {"return": ""}


def quick(s):
    """The step with its wait cut to a few seconds, its text as it is."""
    kind, _, arg = s.partition(":")
    if kind in ("until", "logged") and re.search(r":\d+$", arg):
        return f"{kind}:{arg.rsplit(':', 1)[0]}:3"
    return s


class CensusOrder(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.serial = Path(self.dir.name) / "serial.log"
        self.serial.write_text("[INIT] boot\n")
        step.BEGAN.clear()

    def tearDown(self):
        self.dir.cleanup()

    def take_all(self, lines):
        def machine():
            time.sleep(0.5)
            with open(self.serial, "a") as f:
                f.write("".join(lines))
        t = threading.Thread(target=machine)
        t.start()
        try:
            return [(s, step.run(Q(), quick(s), Path(self.dir.name), str(self.serial))) for s in steps(STEPS)]
        finally:
            t.join()

    def test_every_step_is_met_by_one_census_telling(self):
        taken = self.take_all(SAID)
        self.assertEqual([s for s, ok in taken if not ok], [])

    def test_the_steps_read_the_pointer_row(self):
        said = [s.partition(":")[2].rsplit(":", 1)[0] for s in steps(STEPS)]
        self.assertIn("[CENSUS] pointer up", said)

    def test_a_census_with_no_pointer_up_fails_the_steps(self):
        taken = self.take_all([l for l in SAID if "pointer up" not in l])
        self.assertTrue(any(not ok for _, ok in taken))


if __name__ == "__main__":
    unittest.main()
