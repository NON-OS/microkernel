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

"""The watcher against real child processes: one that writes the last line of the firmware and then hangs is stopped within seconds, child and all; one that
exits keeps its own status; one that hangs past the budget is stopped."""

import os
import sys
import tempfile
import time
import unittest

from hwmatrix import watch

HANG = "import sys, time\nopen(sys.argv[1], 'w').write(sys.argv[2])\ntime.sleep(600)\n"


class Watch(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.serial = os.path.join(self.dir.name, "serial.log")

    def tearDown(self):
        self.dir.cleanup()

    def run_child(self, code, text, budget=30):
        argv = [sys.executable, "-c", code, self.serial, text]
        started = time.monotonic()
        rc, out = watch.run(argv, self.dir.name, dict(os.environ), self.serial, budget)
        return rc, out, time.monotonic() - started

    def test_nothing_left_to_boot_stops_it(self):
        rc, out, took = self.run_child(HANG, "BdsDxe: x\n" + watch.NOTHING_LEFT + "\n")
        self.assertIsNone(rc)
        self.assertIn(watch.STOPPED, out)
        self.assertLess(took, 20)

    def test_an_exit_keeps_its_status(self):
        rc, out, _ = self.run_child("import sys\nprint('bye')\nsys.exit(3)\n", "")
        self.assertEqual(rc, 3)
        self.assertIn("bye", out)
        self.assertNotIn(watch.STOPPED, out)

    def test_a_hang_past_the_budget_is_stopped(self):
        rc, out, took = self.run_child(HANG, "still booting\n", budget=3)
        self.assertEqual(rc, -1)
        self.assertIn("hung", out)
        self.assertLess(took, 20)


if __name__ == "__main__":
    unittest.main()
