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
"""The USB cells: a boot that never asks the disk cannot show the stick
served, so they boot the disk-probe kernel, and a stick of 512-byte blocks
must be settled on with the probe's sector matching the loader's copy,
while one of 4096-byte blocks must be passed over by name."""

import re
import unittest
from pathlib import Path

from .cells import CELLS
from .usb import MATCHES, STORE, passed_over, verdict

ROOT = Path(__file__).resolve().parents[2]
STICK = next(c for c in CELLS if c.name == "q35-usb-stick")
BIG = next(c for c in CELLS if c.name == "q35-usb-stick-4k")
BOUND = "[USB-MSC] port 1: bound, 20480 blocks of {} bytes\n"


class Usb(unittest.TestCase):
    def test_a_stick_read_through_matches_what_the_loader_read(self):
        good = BOUND.format(512) + STORE + "\n" + MATCHES + "\n"
        self.assertEqual(verdict(STICK, good), [])
        differs = good.replace("matches", "differs from")
        self.assertIn("the disk probe said: [DISK-PROBE] a store sector read from the disk differs "
                      "from the loader's copy", verdict(STICK, differs))
        self.assertIn("the disk probe never read the stick", verdict(STICK, good.replace(MATCHES, "")))
        self.assertIn("the block layer did not settle on the USB stick", verdict(STICK, good.replace(STORE, "")))

    def test_a_stick_of_bigger_blocks_is_passed_over_by_name(self):
        good = BOUND.format(4096) + passed_over(4096) + "\n"
        self.assertEqual(verdict(BIG, good), [])
        self.assertIn("the 4096-byte stick was never passed over by name", verdict(BIG, BOUND.format(4096)))
        self.assertIn("the block layer settled on a stick it cannot address", verdict(BIG, good + STORE))
        self.assertIn("stick bound with 512-byte blocks, 4096 given", verdict(BIG, BOUND.format(512)))

    def test_the_lines_are_the_kernels(self):
        rule = (ROOT / "src/hardware/block_device/probe_rule.rs").read_text()
        self.assertIn(f'MATCHES: &str =\n    "{MATCHES}";', rule)
        fit = (ROOT / "src/hardware/block_device/rows/usb_msc_fit.rs").read_text()
        self.assertIn('"[BLOCK] USB mass-storage device uses {}-byte blocks; only 512 is addressed, not used"', fit)

    def test_every_usb_cell_boots_the_probe_kernel(self):
        self.assertEqual({c.profile for c in CELLS if c.usb_block}, {"usb"})
        self.assertFalse([c.name for c in CELLS if c.profile == "usb" and not c.usb_block])
        mk = (ROOT / "mk/40-boot-verify.mk").read_text()
        rule = mk[mk.index("nonos-mk-boot-matrix-kernel-usb:"):mk.index("nonos-mk-boot-matrix-esp-usb:")]
        self.assertTrue(re.search(r"\$\(_boot_comma\)nonos-matrix-usb-probe\)", rule), rule)
        self.assertIn("\t$(call nonos_matrix_esp,usb,nonos-mk-boot-matrix-kernel-usb)", mk)


if __name__ == "__main__":
    unittest.main()
