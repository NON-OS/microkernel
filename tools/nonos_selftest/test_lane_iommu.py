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

"""Every selftest lane boots behind an IOMMU, or is named as one that may
run without and says why: a lane with none ran the Linux suite into the
stop of its kernel at its first line."""

import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))

from nonos_selftest import boots

CAPSULE_IOMMU = ["--lane", "iommu=intel"]
MAKE_IOMMU = "QEMU_IOMMU=intel"


def names_iommu(b):
    """Whether the boot command puts the machine behind a unit."""
    if b.cmd[0] == "make":
        return MAKE_IOMMU in b.cmd
    return any(b.cmd[i:i + 2] == CAPSULE_IOMMU for i in range(len(b.cmd)))


class LaneIommu(unittest.TestCase):
    root = "/r"

    def test_every_lane_names_an_iommu_or_is_named_without(self):
        for b in boots.plan(boots.CHOICES, self.root, "o"):
            if b.name in boots.WITHOUT_IOMMU:
                continue
            self.assertTrue(names_iommu(b), f"{b.name} boots a machine with no IOMMU")

    def test_a_lane_without_says_why_and_takes_one_when_asked(self):
        for name, why in boots.WITHOUT_IOMMU.items():
            self.assertIn(name, boots.CHOICES)
            self.assertTrue(why.strip(), name)
            (plain,) = boots.plan([name], self.root, "o")
            self.assertFalse(names_iommu(plain), f"{name} names a unit already, so it is not one without")
            (b,) = boots.plan([name], self.root, "o", iommu=True)
            self.assertTrue(names_iommu(b), f"{name} takes no IOMMU with --iommu")

    def test_each_make_lane_boot_names_the_unit_and_its_build_does_not(self):
        for name in ("attest", "linux"):
            (b,) = boots.plan([name], self.root, "o")
            self.assertIn(MAKE_IOMMU, b.cmd, name)
            self.assertNotIn(MAKE_IOMMU, b.build, f"{name}: the unit is the machine of the boot, not of its image")

    def test_the_make_switch_is_the_one_mk_reads(self):
        here = os.path.dirname(os.path.abspath(__file__))
        with open(os.path.join(here, "../../mk/10-qemu.mk"), encoding="utf-8") as f:
            mk = f.read()
        unit = mk.split("ifeq ($(QEMU_IOMMU),intel)", 1)[1].split("else", 1)[0]
        self.assertIn("kernel-irqchip=split -device intel-iommu,", unit)
        self.assertIn("qemu_devices = $(call iommu_virtio_args,$(1))", unit)
        for recipe, path in (("nonos-mk-run-serial-log-boot:", "40-boot-qemu.mk"),
                             ("nonos-mk-attest-refusal-boot:", "25-attest-refusal.mk")):
            with open(os.path.join(here, "../../mk", path), encoding="utf-8") as f:
                body = f.read().split(recipe, 1)[1].split("\n\n", 1)[0]
            self.assertIn("$(QEMU_MACHINE_ARGS)", body, recipe)
            self.assertIn("$(call qemu_devices,", body, recipe)
            self.assertNotIn("-machine q35", body, recipe)


if __name__ == "__main__":
    unittest.main()
