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

"""--usb-data puts the data disk on the xHCI controller as USB mass storage
and nothing else moves: the ESP stays the FAT drive, the disk keeps its id,
no virtio-blk device is left behind, and its USB device comes after the
controller it plugs into."""

import unittest

from nonos_qemu.machine import devices, disks, usb_data_disk


class UsbData(unittest.TestCase):
    BOOT = ("/esp", "/data.img")

    def test_the_data_disk_moves_to_usb(self):
        args = disks(self.BOOT, None, False, usb_data=True)
        self.assertEqual(args, ["-drive", "format=raw,file=fat:rw:/esp",
                                "-drive", "file=/data.img,if=none,id=vd0,format=raw"])
        self.assertEqual(usb_data_disk(), ["-device", "usb-storage,bus=xhci.0,drive=vd0,removable=on"])

    def test_the_controller_it_needs_is_made_by_devices(self):
        # QEMU refuses a device whose bus does not exist yet ("Bus 'xhci.0'
        # not found"), so the launcher puts usb_data_disk after devices().
        self.assertIn("qemu-xhci,id=xhci", devices("off", None, None))

    def test_without_it_nothing_changes(self):
        args = disks(self.BOOT, None, False)
        self.assertEqual(args, ["-drive", "format=raw,file=fat:rw:/esp",
                                "-drive", "file=/data.img,if=none,id=vd0,format=raw",
                                "-device", "virtio-blk-pci,drive=vd0"])

    def test_a_slow_data_disk_is_held_to_its_rate(self):
        args = disks(self.BOOT, None, False, throttle=1048576)
        self.assertEqual(args[3], "file=/data.img,if=none,id=vd0,format=raw,throttling.bps-total=1048576")
        args = disks(self.BOOT, None, False, cache="none", throttle=4096)
        self.assertEqual(args[3], "file=/data.img,if=none,id=vd0,format=raw,cache=none,throttling.bps-total=4096")
        self.assertNotIn("throttling", " ".join(disks(self.BOOT, None, False)))

    def test_a_data_disk_read_past_the_page_cache(self):
        args = disks(self.BOOT, None, False, cache="none")
        self.assertEqual(args[3], "file=/data.img,if=none,id=vd0,format=raw,cache=none")


if __name__ == "__main__":
    unittest.main()
