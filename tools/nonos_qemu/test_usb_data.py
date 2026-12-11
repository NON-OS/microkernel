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
and no virtio-blk device is left behind."""

import unittest

from nonos_qemu.machine import disks


class UsbData(unittest.TestCase):
    BOOT = ("/esp", "/data.img")

    def test_the_data_disk_moves_to_usb(self):
        args = disks(self.BOOT, None, False, usb_data=True)
        self.assertIn("usb-storage,bus=xhci.0,drive=vd0,removable=on", args)
        self.assertNotIn("virtio-blk-pci,drive=vd0", args)
        self.assertIn("format=raw,file=fat:rw:/esp", args)
        self.assertIn("file=/data.img,if=none,id=vd0,format=raw", args)

    def test_without_it_nothing_changes(self):
        args = disks(self.BOOT, None, False)
        self.assertEqual(args, ["-drive", "format=raw,file=fat:rw:/esp",
                                "-drive", "file=/data.img,if=none,id=vd0,format=raw",
                                "-device", "virtio-blk-pci,drive=vd0"])


if __name__ == "__main__":
    unittest.main()
