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

"""The [CAP-LIFE] rule over serial logs (life.py); nothing here boots."""

import unittest

from .judge import judge
from .life import life_failures
from .sample import passing


class Life(unittest.TestCase):
    def test_a_passing_boot_reports_every_case_closed(self):
        attest, capsule, linux, lab = passing()
        self.assertEqual(life_failures(capsule), [])
        self.assertEqual(judge([attest, capsule, linux, lab]).bad, [])

    def test_a_leaked_table_fails_the_boot(self):
        attest, capsule, linux, lab = passing()
        leaked = capsule.replace(
            "[CAP-LIFE] kill pid 44 threads 8: table closed, pid free",
            "[CAP-LIFE] kill LEAKED pid 44: table open true, pid taken true, pids still running [51]")
        self.assertEqual(life_failures(leaked), ["kill: LEAKED pid 44: table open true, pid taken true, pids still running [51]"])
        self.assertIn("a process's table outlived it: kill: LEAKED pid 44: table open true, pid taken true, "
                      "pids still running [51]", judge([attest, leaked, linux, lab]).bad)

    def test_a_case_that_never_reported_fails_the_boot(self):
        _, capsule, _, _ = passing()
        missing = capsule.replace("[CAP-LIFE] worker-fault pid 43 threads 8: table closed, pid free\n", "")
        self.assertEqual(life_failures(missing), ["worker-fault: never reported"])

    def test_a_spawn_refused_is_not_a_pass(self):
        _, capsule, _, _ = passing()
        refused = capsule.replace("[CAP-LIFE] exit-group pid 42 threads 8: table closed, pid free",
                                  "[CAP-LIFE] exit-group spawn refused")
        self.assertEqual(life_failures(refused), ["exit-group: spawn refused"])

    def test_only_the_capsule_boot_is_held_to_it(self):
        attest, _, linux, lab = passing()
        for log in (attest, linux, lab):
            self.assertEqual(life_failures(log), [])


if __name__ == "__main__":
    unittest.main()
