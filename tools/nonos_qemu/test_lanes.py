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

"""The lanes' lines; nothing here starts QEMU. Run them with
python3 -m unittest discover -s tools/nonos_qemu -p 'test_*.py'."""

import os
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from nonos_qemu import lanes  # noqa: E402
from nonos_qemu.lane_disks import DISKS  # noqa: E402

ALL = [n for n in lanes.NAMES if not n.startswith(("nic=", "iommu=", "gpu=", "battery="))
       and n not in ("bochs-display", "data=ahci", "hda=none", "nic-pull", "usb-data-pull",
                     "usb-stick-pull")]
ALL += ["nic=igb", "iommu=intel", "battery=low"]


def ids(args):
    """Every id= (and -blockdev node-name=) and every drive= the lines name."""
    pairs = [p for line in args for p in line.split(",")]
    made = [p.split("=", 1)[1] for p in pairs if p.startswith(("id=", "node-name="))]
    return made, [p[6:] for p in pairs if p.startswith("drive=")]


class Lanes(unittest.TestCase):
    def test_every_lane_together_is_one_machine(self):
        p = lanes.plan(ALL, "/d")
        made, used = ids(p.args)
        self.assertEqual(len(made), len(set(made)), "an id given twice")
        self.assertTrue(set(used) <= set(made), "a drive= with no -drive")
        self.assertTrue(all(i.startswith("lane-") for i in made))
        self.assertEqual(p.swaps, {"nic": "igb", "tpm": "tpm-tis", "gpu": "vmware-svga",
                                   "iommu": "intel", "audio": "beside-nic",
                                   "data": "nvme,serial=NONOS-DATA",
                                   "target": "virtio-blk-pci,serial=NONOS-TARGET"})

    def test_a_battery_lane_writes_its_table_and_adds_it(self):
        from nonos_qemu import battery
        p = lanes.plan(["battery=low"], "/a dir")
        self.assertEqual(p.args, ["-acpitable", "file=/a dir/lane-battery.aml"])
        self.assertEqual(p.images, [("/a dir/lane-battery.aml", battery.ssdt(5, False, False))])
        with self.assertRaises(lanes.LaneError):
            lanes.plan(["battery=low", "battery=full"], "/d")
        self.assertEqual(len(lanes.plan(["battery=full", "battery=full"], "/d").images), 1)

    def test_a_table_is_written_each_time_and_a_disk_kept(self):
        import tempfile
        with tempfile.TemporaryDirectory() as d:
            disk, aml = os.path.join(d, "x.img"), os.path.join(d, "lane-battery.aml")
            lanes.make_images([(disk, 4096), (aml, b"one")])
            with open(disk, "r+b") as f:
                f.write(b"kept")
            lanes.make_images([(disk, 4096), (aml, b"two")])
            with open(disk, "rb") as f:
                self.assertEqual(f.read(4), b"kept")
            with open(aml, "rb") as f:
                self.assertEqual(f.read(), b"two")

    def test_a_lanes_disk_is_its_own_and_a_power_of_two(self):
        p = lanes.plan([*DISKS, "emmc"], "/a dir")
        self.assertEqual(len(p.images), len(DISKS), "a lane named twice is one lane")
        for path, size in p.images:
            self.assertEqual(os.path.dirname(path), "/a dir")
            self.assertEqual(size & (size - 1), 0, path)
            one = any(w.startswith(f"file={path},") or w.endswith(f"file.filename={path}") for w in p.args)
            self.assertTrue(one, "a path is one argument")

    def test_one_nic_a_known_one(self):
        for bad in (["nic=e1000", "nic=igb"], ["nic=virtio-net-pci"], ["emmc", "sdcard"]):
            with self.assertRaises(lanes.LaneError, msg=bad):
                lanes.plan(bad, "/d")
        self.assertEqual(lanes.plan(["nic=e1000", "nic=e1000"], "/d").swaps, {"nic": "e1000"})


if __name__ == "__main__":
    unittest.main()
