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

"""A boot the kernel stopped on purpose ends its lane at once, named
(halt.py); a [FATAL] quoted inside another line does not."""

import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

from nonos_selftest import boots, capsule_lane, halt, linux_lane  # noqa: E402

STOP = "[FATAL] IOMMU: no IOMMU is confining device DMA\n"


class Halt(unittest.TestCase):
    def test_a_fatal_line_names_why(self):
        self.assertEqual(halt.fatal("UEFI\n" + STOP),
                         "the kernel stopped the boot: '[FATAL] IOMMU: no IOMMU is confining device DMA'")

    def test_a_fatal_quoted_in_another_line_is_not_a_stop(self):
        self.assertIsNone(halt.fatal("[GUEST] fs refused open [FATAL] x errno=2\n"))
        self.assertIsNone(halt.fatal("[INFO] boot\n"))

    def test_the_linux_boot_ends_before_its_first_attack(self):
        why = linux_lane.Stalled(clock=lambda: 0.0)("UEFI\n" + STOP)
        self.assertIn("the kernel stopped the boot", why)

    def test_the_capsule_boot_ends_too(self):
        cannot = capsule_lane.capsule_cannot_finish(capsule_lane.Stalled(clock=lambda: 0.0))
        self.assertIn("the kernel stopped the boot", cannot("UEFI\n" + STOP))
        self.assertIsNone(cannot("UEFI\n"))

    def test_every_boot_of_the_plan_ends_on_it(self):
        with tempfile.TemporaryDirectory() as d:
            for b in boots.plan(None, d, "o"):
                self.assertIn("the kernel stopped the boot", b.fail("UEFI\n" + STOP), b.name)


if __name__ == "__main__":
    unittest.main()
