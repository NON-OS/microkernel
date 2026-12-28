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
consent passes only when the boot stops on the card (NKA-2026-030). A q35
under AMD-Vi has a unit in service, and passes on its own lines."""

import unittest
from pathlib import Path

from .cell import Cell
from .cells import CELLS
from .qemu import IOMMU_DEVICES
from .verdict import judge

PC = Cell("i440fx-up", "up", "pc", 1, stops=True)
Q35 = Cell("q35-noiommu-up", "up", "q35", 1, stops=True)
AMD = next(c for c in CELLS if c.name == "q35-amdvi-up")
# What the AMD-Vi cell's boot says of its unit (q35-amdvi-up in the matrix).
AMD_UP = ("[AMD-VI] IVRS present; the AMD-Vi units are brought up next\n"
          "[AMD-VI] IOMMU translation enabled, units=1 reserved=0\n"
          "[AMD-VI] every other requester id blocked, its interrupts refused\n"
          "[IOMMU] amd-vi present, enforcing=1, unconfined grants=0, identity devices=0\n")
REFUSED = ("[IOMMU] posture=refused reason=no-remapping-hardware-described profile=Standard "
           "built=1 consent=0; every bus-master claim is refused\n")
STOP = ("[FATAL] IOMMU: no IOMMU is confining device DMA, so devices would reach all memory; "
        "turn on VT-d or AMD-Vi in the firmware, or switch DMA protection off "
        "in the boot menu\n")


class Stop(unittest.TestCase):
    def test_a_stop_on_the_card_passes(self):
        self.assertEqual(judge(PC, REFUSED + STOP, False, "fatal"), [])

    def test_a_boot_that_goes_on_fails(self):
        went = REFUSED + "[INIT] Capsules spawned\n"
        self.assertIn("the boot did not stop on the DMA protection card", judge(PC, went, True, ""))
        self.assertIn("the boot went on with no IOMMU and no consent", judge(PC, went, True, ""))
        taken = "[IOMMU] posture=dma-allowlist reason=x profile=Standard built=1 consent=1\n" + STOP
        self.assertIn("no refused posture line with consent=0", judge(PC, taken, False, ""))

    def test_a_q35_with_no_unit_stops_as_an_i440fx_does(self):
        self.assertEqual(judge(Q35, REFUSED + STOP, False, "fatal"), [])
        self.assertIn("the boot went on with no IOMMU and no consent",
                      judge(Q35, REFUSED + "[INIT] Capsules spawned\n", True, ""))

    def test_amd_vi_in_service_is_judged_on_its_unit(self):
        self.assertFalse(AMD.stops)
        bad = judge(AMD, AMD_UP, False, "timed out")
        self.assertFalse([b for b in bad if "posture" in b or "AMD-Vi" in b or "remapped" in b], bad)
        self.assertIn("amd-iommu never reported devices remapped",
                      judge(AMD, AMD_UP.replace("every other requester id blocked", "x"), False, ""))
        self.assertIn("the kernel never put the AMD-Vi unit in service",
                      judge(AMD, AMD_UP.replace("translation enabled", "x"), False, ""))
        unconfined = AMD_UP.replace("enforcing=1", "enforcing=0")
        self.assertIn("posture amd-vi enforcing=0, expected amd-vi enforcing=1", judge(AMD, unconfined, False, ""))

    def test_the_matrix_gives_the_units_the_qemu_lanes_give(self):
        lanes = (Path(__file__).resolve().parents[2] / "tools/nonos_qemu/iommu.py").read_text()
        for kind, unit in IOMMU_DEVICES.items():
            if kind == "amd-iommu-noir":
                unit = unit.replace("intremap=off", "intremap=on")
            self.assertIn(f'"{unit}"', lanes, unit)
            self.assertIn("intremap=on", unit)

    def test_only_cells_with_no_unit_in_service_stop(self):
        stopping = {c.name for c in CELLS if c.stops}
        self.assertEqual(stopping, {"i440fx-up", "i440fx-smp4", "q35-noiommu-up"})
        for c in CELLS:
            if not c.stops:
                self.assertIn(c.iommu, ("intel-iommu", "amd-iommu", "amd-iommu-noir"), c.name)


if __name__ == "__main__":
    unittest.main()
