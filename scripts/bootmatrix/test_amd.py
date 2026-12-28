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
"""The AMD-Vi cells: device DMA answered through the unit, and interrupt
remapping on, or off and said so. Every boot of the first matrix run let
DMA pass the unit untranslated (QEMU without dma-remap); xHCI never
completed a command in any of them, while the census, taken on a clock,
went red in only some."""

import unittest
from types import SimpleNamespace

from .cells import CELLS
from .iommu import judge
from .qemu import command

AMD = next(c for c in CELLS if c.name == "q35-amdvi-up")
NOIR = next(c for c in CELLS if c.name == "q35-amdvi-noir-up")

UNIT = ("[AMD-VI] IOMMU translation enabled, units=1 reserved=0\n"
        "[AMD-VI] every other requester id blocked, its interrupts refused\n"
        "[IOMMU] amd-vi present, enforcing=1, unconfined grants=0, identity devices=0\n")
CAPS = "[IOMMU] capabilities aw=48 ir={} snoop=1 pages=0x0000000000001000 domains=256\n"
OFF = "[AMD-VI] interrupt remapping off: IVRS names no I/O APIC, so message interrupts are refused\n"
ANSWERED = ("[AMD-VI] confined to its capsule's domain\n"
            "[driver_xhci] running\n[driver_xhci] noop ok\n")
ON_BOOT = UNIT + CAPS.format(1) + ANSWERED
STOPPED = "[AMD-VI] interrupts stopped at the unit: none remapped, the driver polls or takes its line\n"
OFF_BOOT = UNIT + OFF + CAPS.format(0) + STOPPED + ANSWERED


class Amd(unittest.TestCase):
    def test_a_boot_whose_device_dma_answers_passes(self):
        self.assertEqual(judge(AMD, ON_BOOT, True), [])
        self.assertEqual(judge(NOIR, OFF_BOOT, True), [])

    def test_dma_that_never_comes_back_fails_the_cell(self):
        # The first run: the unit up, xHCI running, no command ever completed.
        silent = ON_BOOT.replace("[driver_xhci] noop ok\n", "")
        self.assertIn("no device answered through the AMD-Vi unit: xHCI never completed a command",
                      judge(AMD, silent, True))
        self.assertEqual(judge(AMD, silent, False), [], "judged only once the boot is ready")

    def test_interrupt_remapping_is_judged_as_the_cell_asks(self):
        self.assertIn("interrupt remapping ir=0, expected ir=1", judge(AMD, OFF_BOOT, True))
        self.assertIn("interrupt remapping said off", judge(AMD, ON_BOOT + OFF, True))
        self.assertIn("interrupt remapping ir=1, expected ir=0", judge(NOIR, ON_BOOT, True))
        self.assertIn("interrupt remapping never said off", judge(NOIR, OFF_BOOT.replace(OFF, ""), True))
        self.assertIn("no [IOMMU] capabilities line", judge(AMD, UNIT + ANSWERED, True))

    def test_a_confinement_line_under_amd_vi_names_amd_vi(self):
        # The first run: every claim and release tagged as VT-d.
        old = ON_BOOT.replace("[AMD-VI] confined", "[VT-D] confined")
        bad = judge(AMD, old, True)
        self.assertIn("a line under AMD-Vi names VT-d", bad)
        self.assertIn("no claim was confined under the AMD-Vi tag", bad)
        self.assertIn("a line under AMD-Vi names VT-d",
                      judge(NOIR, OFF_BOOT + "[VT-D] released and denied\n", False))

    def test_the_cell_without_remapping_keeps_dma_remapped(self):
        paths = SimpleNamespace(qemu="qemu", esp={"up": "esp"}, ovmf="ovmf", extra="")
        argv = command(NOIR, paths, "kvm", "serial.log", "blk.img", "vars.fd")
        self.assertIn("amd-iommu,intremap=off,dma-remap=on", argv)
        self.assertIn("q35,kernel-irqchip=split", argv)
        self.assertFalse(NOIR.stops)

    def test_with_nothing_remapped_a_claim_goes_ahead_with_its_interrupts_stopped(self):
        # The first such run: every claim refused, no screen, disk or USB.
        refused = OFF_BOOT.replace(STOPPED, "[AMD-VI] refused: interrupts not remapped\n")
        bad = judge(NOIR, refused, True)
        self.assertIn("no claim went ahead with its interrupts stopped at the AMD-Vi unit", bad)
        self.assertIn("a claim was refused for its interrupts", bad)
        alias = OFF_BOOT + "[AMD-VI] refused: interrupts of 02:00.0 pass the unit\n"
        self.assertEqual(judge(NOIR, alias, True), ["a claim was refused for its interrupts"])
        self.assertEqual(judge(AMD, ON_BOOT, True), [], "with remapping on no such line is asked")


if __name__ == "__main__":
    unittest.main()
