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
"""The refusal witnesses: a cell with no IOMMU unit in service and no
consent passes only when the boot stops on the card (NKA-2026-030)."""

import unittest

from .cell import Cell
from .cells import CELLS
from .verdict import judge

PC = Cell("i440fx-up", "up", "pc", 1, stops=True)
AMD = Cell("q35-amdvi-up", "up", "q35", 1, iommu="amd-iommu", stops=True)
REFUSED = ("[IOMMU] posture=refused reason=no-remapping-hardware-described profile=Standard "
           "built=1 consent=0; every bus-master claim is refused\n")
STOP = ("[FATAL] IOMMU: no IOMMU is confining device DMA, so devices would reach all memory; "
        "turn on VT-d or AMD-Vi in the firmware, or choose the red No DMA protection entry "
        "of the boot menu\n")


class Stop(unittest.TestCase):
    def test_a_stop_on_the_card_passes(self):
        self.assertEqual(judge(PC, REFUSED + STOP, False, "fatal"), [])

    def test_a_boot_that_goes_on_fails(self):
        went = REFUSED + "[INIT] Capsules spawned\n"
        self.assertIn("the boot did not stop on the No DMA protection card", judge(PC, went, True, ""))
        self.assertIn("the boot went on with no IOMMU and no consent", judge(PC, went, True, ""))
        taken = "[IOMMU] posture=dma-allowlist reason=x profile=Standard built=1 consent=1\n" + STOP
        self.assertIn("no refused posture line with consent=0", judge(PC, taken, False, ""))

    def test_the_amd_witness_names_the_unit_it_does_not_drive(self):
        self.assertIn("kernel never named the AMD-Vi hardware it does not drive",
                      judge(AMD, REFUSED + STOP, False, ""))
        self.assertEqual(judge(AMD, "[AMD-VI] IVRS present\n" + REFUSED + STOP, False, ""), [])

    def test_only_cells_with_no_unit_in_service_stop(self):
        stopping = {c.name for c in CELLS if c.stops}
        self.assertEqual(stopping, {"i440fx-up", "i440fx-smp4", "q35-amdvi-up"})
        for c in CELLS:
            if not c.stops:
                self.assertEqual(c.iommu, "intel-iommu", c.name)


if __name__ == "__main__":
    unittest.main()
