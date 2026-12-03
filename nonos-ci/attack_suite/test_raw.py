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



"""Raw sockets: absent outside a lab build, refused by net.raw within one."""

import unittest

from .judge import judge
from .sample import passing

INJECT = "net.raw's OPEN to inject without RawNetInject"


class Raw(unittest.TestCase):
    def test_the_lab_boot_alone_passes(self):
        lab = passing()[3]
        self.assertEqual(judge([lab], ["lab"]).bad, [])

    def test_an_open_net_raw_granted_fails(self):
        lab = passing()[3].replace(f"refused: {INJECT} EPERM (1)", f"ESCAPED: {INJECT}, the service answered status 0")
        self.assertIn(f"raw-escape: ESCAPED: {INJECT}, the service answered status 0", judge([lab], ["lab"]).bad)

    def test_an_open_refused_for_another_reason_proves_no_row(self):
        # No card, or the sockets all taken: refused, but not for the bits.
        lab = passing()[3].replace(f"{INJECT} EPERM (1)", f"{INJECT} EINVAL (22)")
        self.assertIn("matrix row raw sockets: the bits, at net.raw: no refusal matching "
                      "'OPEN to inject without RawNetInject EPERM'", judge([lab], ["lab"]).bad)

    def test_net_raw_in_a_selftest_image_fails_it(self):
        # The selftest boot is no lab build: finding net.raw there is the fault.
        capsule = passing()[1]
        line = next(l for l in capsule.splitlines(keepends=True) if "raw-absent" in l)
        bad = judge([capsule.replace(line, "")], ["capsule"]).bad
        self.assertIn("raw-absent: never attempted", bad)

    def test_a_lab_boot_with_no_raw_attempt_fails(self):
        self.assertIn("raw-escape: never attempted", judge(["[ATTACK-START] capsule pid 52\n"], ["lab"]).bad)


if __name__ == "__main__":
    unittest.main()
