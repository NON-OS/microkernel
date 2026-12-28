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
"""The cell that expects a transitional virtio device refused carries that
device as its only rng: beside a confined rng, the rng driver took the
confined one and never claimed the transitional, so nothing was refused."""

import unittest
from types import SimpleNamespace

from .cells import CELLS
from .qemu import command
from .virtio import CONFINED, LEGACY_RNG, legacy_only

LEGACY = next(c for c in CELLS if c.legacy_virtio)
EXTRA = "-device virtio-vga -device qemu-xhci,id=xhci -device virtio-rng-pci"


def argv(cell):
    paths = SimpleNamespace(qemu="qemu", esp={"up": "esp", "smp": "esp", "eth": "esp", "usb": "esp"}, ovmf="ovmf",
                            extra=EXTRA)
    return command(cell, paths, "kvm", "serial.log", "blk.img", "vars.fd")


def rngs(args):
    return [args[i + 1] for i, a in enumerate(args) if a == "-device" and args[i + 1].startswith("virtio-rng")]


class LegacyOnly(unittest.TestCase):
    def test_the_transitional_rng_is_the_only_one(self):
        self.assertEqual(rngs(argv(LEGACY)), [LEGACY_RNG[1]])
        self.assertNotIn("iommu_platform", LEGACY_RNG[1])

    def test_every_other_iommu_cell_keeps_its_confined_rng(self):
        cell = next(c for c in CELLS if c.name == "q35-up")
        self.assertEqual(rngs(argv(cell)), ["virtio-rng-pci" + CONFINED])

    def test_only_rngs_are_dropped(self):
        args = ["-device", "virtio-rng-pci" + CONFINED, "-device", "virtio-vga", "-drive", "virtio-rng-pci"]
        self.assertEqual(legacy_only(args), ["-device", "virtio-vga", "-drive", "virtio-rng-pci", *LEGACY_RNG])


if __name__ == "__main__":
    unittest.main()
