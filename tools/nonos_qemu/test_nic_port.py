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

"""The nic-pull lane's command line; nothing here starts QEMU."""

import os
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from nonos_qemu import iommu, lanes, machine, nic_port  # noqa: E402
from nonos_qemu.test_iommu import base, values  # noqa: E402


def pulled(*names):
    swaps = lanes.plan(["nic-pull", *names], "/d").swaps
    return swaps, nic_port.apply(base(swaps), swaps)


class NicPort(unittest.TestCase):
    def test_no_lane_leaves_the_machine_alone(self):
        self.assertEqual(nic_port.apply(base(), {}), base())
        swaps = lanes.plan(["nic=e1000", "iommu=intel"], "/d").swaps
        self.assertEqual(nic_port.apply(base(swaps), swaps), base(swaps))

    def test_the_nic_sits_behind_its_own_port_with_an_id(self):
        swaps, cmd = pulled("nic=e1000")
        self.assertEqual(swaps["nicport"], "pull")
        devices = values(cmd, "-device")
        port = devices.index(nic_port.PORT)
        self.assertEqual(devices[port + 1], "e1000,netdev=net0,bus=lane-nic-port,id=lane-nic")
        self.assertEqual(sum(d.endswith("netdev=net0") for d in devices), 0)

    def test_the_virtio_nic_can_be_pulled_too(self):
        _, cmd = pulled()
        self.assertIn("virtio-net-pci,netdev=net0,bus=lane-nic-port,id=lane-nic", values(cmd, "-device"))

    def test_the_port_comes_after_the_remapping_unit(self):
        swaps, cmd = pulled("nic=e1000", "iommu=intel")
        devices = values(iommu.apply(cmd, swaps["iommu"]), "-device")
        self.assertLess(devices.index("intel-iommu,intremap=on,caching-mode=on"), devices.index(nic_port.PORT))

    def test_what_cannot_be_pulled_is_refused(self):
        with self.assertRaises(ValueError):
            pulled("nic=usb-net")
        with self.assertRaises(lanes.LaneError):
            lanes.plan(["nic-pull", "hda-beside-nic", "nic=e1000e"], "/d")
        no_nic = ["qemu-system-x86_64", *machine.devices("none", None, None, {"nicport": "pull"})]
        with self.assertRaises(ValueError):
            nic_port.apply(no_nic, {"nicport": "pull"})
        with self.assertRaises(ValueError):
            nic_port.apply(base(), {"nicport": "push"})


if __name__ == "__main__":
    unittest.main()
