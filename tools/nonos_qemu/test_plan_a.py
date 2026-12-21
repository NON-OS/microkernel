# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The machine of the Plan-A runtime lane (nonos-ci/plan-a-runtime.sh), the
boot the benchmark measures: it is the iommu=intel lane of iommu.py, read
from the script itself, since the kernel stops a boot no IOMMU confines.
Each planted revert, the unit or ACCESS_PLATFORM of one device dropped, is
caught."""

import os
import shlex
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from nonos_qemu import iommu  # noqa: E402

SCRIPT = os.path.join(HERE, "..", "..", "nonos-ci", "plan-a-runtime.sh")
UNIT = "-device " + iommu.UNITS["intel"] + " "
PLANTS = {
    "the IOMMU unit dropped": (UNIT, ""),
    "the rng sent around the IOMMU": ("virtio-rng-pci" + iommu.THROUGH, "virtio-rng-pci"),
}


def words(text):
    """The QEMU command line of the script, its continuation lines joined."""
    start = text.index('"$QEMU_BIN" \\\n')
    end = text.index("-no-reboot &", start)
    return shlex.split(text[start:end].replace("\\\n", " "))


def plain(cmd):
    """The command line with the IOMMU of the intel lane taken out."""
    out, i = [], 0
    while i < len(cmd):
        word = cmd[i]
        if word == "-device" and cmd[i + 1] == iommu.UNITS["intel"]:
            i += 2
            continue
        if word == "-machine":
            out += [word, cmd[i + 1].replace(",kernel-irqchip=split", "")]
            i += 2
            continue
        out.append(word.replace(iommu.THROUGH, ""))
        i += 1
    return out


def is_lane(text):
    cmd = words(text)
    return iommu.apply(plain(cmd), "intel") == cmd


class PlanA(unittest.TestCase):
    def setUp(self):
        with open(SCRIPT, encoding="utf-8") as f:
            self.text = f.read()

    def test_the_machine_is_the_intel_iommu_lane(self):
        self.assertTrue(is_lane(self.text))

    def test_every_virtio_device_goes_through_the_iommu(self):
        cmd = words(self.text)
        devices = [cmd[i + 1] for i, w in enumerate(cmd) if w == "-device"]
        virtio = [d for d in devices if d.startswith("virtio-")]
        self.assertEqual(len(virtio), 3)
        for d in virtio:
            self.assertEqual(iommu.behind(d.replace(iommu.THROUGH, "")), d, d)

    def test_each_planted_revert_is_caught(self):
        for name, (now, before) in PLANTS.items():
            self.assertEqual(self.text.count(now), 1, now)
            self.assertFalse(is_lane(self.text.replace(now, before)), f"{name} was not caught")


if __name__ == "__main__":
    unittest.main()
