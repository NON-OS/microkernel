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
served, so they boot the disk-probe kernel, and a stick of 512 or 4096-byte
blocks must be settled on, its GPT naming the partition of the loader and
the sector of the probe matching the copy the loader read, while one of blocks its driver
does not serve must be passed over by name."""

import dataclasses
import re
import unittest
from pathlib import Path

from .cells import CELLS
from .usb import LOADERS, MATCHES, STORE, lines, passed_over, verdict

ROOT = Path(__file__).resolve().parents[2]
STICK = next(c for c in CELLS if c.name == "q35-usb-stick")
BIG = next(c for c in CELLS if c.name == "q35-usb-stick-4k")
BOUND = "[USB-MSC] port 1: bound, 20480 blocks of {} bytes\n"
SEEN = (ROOT / "src/hardware/block_device/seen_line.rs").read_text()
HEAD = '[BLOCK] asked USB stick (driver.usb_msc0): 163840 sectors; the fixed store at LBA 256 holds "NONOSTR1"'
ASKED = HEAD + re.search(r'let boot = if \*boot \{ "([^"]+)" \}', SEEN).group(1) + "\n"
FAILED = HEAD + re.search(r'Shown::Failed => \{\s*"([^"]+)"', SEEN).group(1) + "\n"
ODD = dataclasses.replace(BIG, usb_block=8192)


class Usb(unittest.TestCase):
    def test_a_stick_read_through_matches_what_the_loader_read(self):
        good = BOUND.format(512) + ASKED + STORE + "\n" + MATCHES + "\n"
        self.assertEqual(verdict(STICK, good), [])
        differs = good.replace("matches", "differs from")
        self.assertIn("the disk probe said: [DISK-PROBE] a store sector read from the disk differs "
                      "from the loader's copy", verdict(STICK, differs))
        self.assertIn("the disk probe never read the stick", verdict(STICK, good.replace(MATCHES, "")))
        self.assertIn("the block layer did not settle on the USB stick", verdict(STICK, good.replace(STORE, "")))

    def test_a_stick_of_4096_byte_blocks_is_served_through_its_own_gpt(self):
        good = BOUND.format(4096) + ASKED + STORE + "\n" + MATCHES + "\n"
        self.assertEqual(verdict(BIG, good), [])
        self.assertEqual(lines(BIG), ["[DISK-PROBE] "])
        unread = good.replace(ASKED, FAILED)
        self.assertIn("the GPT of the 4096-byte stick never named the partition of the loader", verdict(BIG, unread))
        self.assertIn("the GPT of the 4096-byte stick was not read: both GPT headers failed", verdict(BIG, unread))
        self.assertIn("the block layer did not settle on the USB stick", verdict(BIG, good.replace(STORE, "")))
        self.assertIn("the disk probe never read the stick", verdict(BIG, good.replace(MATCHES, "")))
        self.assertIn("stick bound with 512-byte blocks, 4096 given", verdict(BIG, good.replace("of 4096", "of 512")))

    def test_a_stick_of_blocks_its_driver_does_not_serve_is_passed_over_by_name(self):
        good = BOUND.format(8192) + passed_over(8192) + "\n"
        self.assertEqual(verdict(ODD, good), [])
        self.assertEqual(lines(ODD), [passed_over(8192)])
        self.assertIn("the 8192-byte stick was never passed over by name", verdict(ODD, BOUND.format(8192)))
        self.assertIn("the block layer settled on a stick it cannot address", verdict(ODD, good + STORE))

    def test_the_lines_are_the_kernels(self):
        rule = (ROOT / "src/hardware/block_device/probe_rule.rs").read_text()
        self.assertIn(f'MATCHES: &str =\n    "{MATCHES}";', rule)
        fit = (ROOT / "src/hardware/block_device/rows/usb_msc_fit.rs").read_text()
        self.assertIn('"[BLOCK] USB mass-storage device uses {}-byte blocks; only 512 is addressed, not used"', fit)
        self.assertRegex(ASKED, LOADERS)
        self.assertIn(FAILED.split("; ", 3)[-1].strip(), "both GPT headers failed; the fixed layout used where its magic is")
        span = (ROOT / "userland/capsule_driver_usb_msc/src/span/mod.rs").read_text()
        self.assertIn("512 | 1024 | 2048 | 4096 => Some(block_len / SECTOR_BYTES),", span)

    def test_every_usb_cell_boots_the_probe_kernel(self):
        self.assertEqual({c.profile for c in CELLS if c.usb_block}, {"usb"})
        self.assertFalse([c.name for c in CELLS if c.profile == "usb" and not c.usb_block])
        mk = (ROOT / "mk/40-boot-verify.mk").read_text()
        rule = mk[mk.index("nonos-mk-boot-matrix-kernel-usb:"):mk.index("nonos-mk-boot-matrix-esp-usb:")]
        self.assertTrue(re.search(r"\$\(_boot_comma\)nonos-matrix-usb-probe\)", rule), rule)
        self.assertIn("$(_boot_comma)capsule-serial-debug$(_boot_comma)", rule, "the drivers of the stick say nothing")
        self.assertIn("\t$(call nonos_matrix_esp,usb,nonos-mk-boot-matrix-kernel-usb)", mk)


if __name__ == "__main__":
    unittest.main()
