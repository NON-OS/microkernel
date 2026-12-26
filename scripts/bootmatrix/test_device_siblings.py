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
"""The HDA-beside-a-NIC device cell (device_table.py): the machine it asks
for, and that hda's claim goes ahead beside the e1000 that holds the group,
each in its own domain. No QEMU here. Run from the repository
root: python3 -m unittest discover -s scripts -p 'test_*.py'."""

import re
import unittest

from bootmatrix.device_table import DEVICE_CELLS, HDA_SHARED, SIBLINGS
from bootmatrix.qemu import command
from bootmatrix.run import Paths

CELL = next(c for c in DEVICE_CELLS if c.name == "q35-iommu-hda-beside-e1000")


def argv():
    paths = Paths("qemu", {"eth": "esp"}, "code.fd", "vars.fd", "blk.img")
    return command(CELL, paths, "tcg", "s.log", "blk", "vars")


def function(model):
    """The PCI function the cell puts `model` at in slot 1b of bus 0."""
    line = next(a for a in SIBLINGS if a.startswith(f"-device {model},"))
    return re.search(r"bus=pcie\.0,addr=1b\.(\d)", line).group(1)


class Siblings(unittest.TestCase):
    def test_both_functions_sit_in_one_slot_of_bus_0_under_the_iommu(self):
        a = argv()
        first = a.index("intel-iommu,intremap=on,caching-mode=on")
        hda = a.index("intel-hda,bus=pcie.0,addr=1b.0,multifunction=on")
        nic = a.index("e1000,netdev=cellnet,bus=pcie.0,addr=1b.1")
        self.assertLess(first, min(hda, nic))
        # Behind a root port QEMU's HDA, with no PCI Express capability, is not
        # its own requester and is refused before its group is read.
        self.assertFalse(any(w.startswith("pcie-root-port") for w in a))
        self.assertEqual(CELL.profile, "eth", "the image with both e1000 and hda")

    def test_hda_shares_the_group_the_e1000_holds(self):
        m = re.fullmatch(r"\[VT-D\] shared: 00:1b\.(\d) reaches it through 00:1b\.(\d) "
                         r"without ACS; driver\.(\w+) holds it, each in its own domain", HDA_SHARED)
        self.assertIsNotNone(m, HDA_SHARED)
        member, hop, holder = m.groups()
        self.assertEqual(member, function("e1000"), "the held member is the NIC")
        self.assertEqual(hop, function("intel-hda"), "the claim that shares is hda's")
        self.assertEqual(holder, "e1000_0")
        self.assertIn(HDA_SHARED, CELL.expect)
        self.assertIn("[HDA] ready: ", CELL.expect)
        self.assertIn("[NET-CORE] bind: interface up on driver.e1000_0", CELL.expect)


if __name__ == "__main__":
    unittest.main()
