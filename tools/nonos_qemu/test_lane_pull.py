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

"""The lanes a row pulls something out of: a stick on the xHCI controller
with a device id, and a machine with no HDA. Each is opt-in; a machine
without them is the one it was. Nothing here starts QEMU."""

import os
import sys
import unittest
from pathlib import Path

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from nonos_qemu import lanes, machine  # noqa: E402

ROOT = Path(HERE).parents[1]


def devices(swaps=None):
    return " ".join(machine.devices("none", None, None, swaps))


class StickPull(unittest.TestCase):
    def test_the_stick_has_an_id_to_pull_it_by(self):
        p = lanes.plan(["xhci-stick-pull"], "/d")
        self.assertIn("-device usb-storage,bus=xhci.0,drive=lane-xhci-stick-pull-disk,removable=on,"
                      "id=lane-xhci-stick", " ".join(p.args))
        self.assertEqual(p.images, [("/d/lane-xhci-stick-pull.img", 256 << 20)])
        self.assertEqual(p.swaps, {})

    def test_the_pulled_stick_can_be_plugged_in_again_by_its_drive(self):
        # QEMU deletes a -drive with the device that used it, so the row's
        # plug, by the same drive, named one gone. A -blockdev node stays.
        args = lanes.plan(["xhci-stick-pull"], "/d").args
        self.assertIn("-blockdev", args)
        node = args[args.index("-blockdev") + 1]
        self.assertIn("node-name=lane-xhci-stick-pull-disk", node.split(","))
        self.assertIn("file.filename=/d/lane-xhci-stick-pull.img", node.split(","))
        self.assertNotIn("-drive", args)
        steps = (ROOT / "userland/usb_msc_proofs/boot/usb-second-stick.steps").read_text()
        self.assertIn("plug:usb-storage,bus=xhci.0,drive=lane-xhci-stick-pull-disk,", steps)

    def test_the_plain_stick_is_as_it_was(self):
        args = " ".join(lanes.plan(["xhci-stick"], "/d").args)
        self.assertNotIn("removable=on,id=", args)
        self.assertIn("usb-storage,bus=xhci.0,drive=lane-xhci-stick-disk,removable=on", args)


class NoHda(unittest.TestCase):
    def test_the_lane_takes_the_hda_away(self):
        p = lanes.plan(["hda=none"], "/d")
        self.assertEqual(p.swaps, {"sound": "none"})
        args = devices(p.swaps)
        self.assertNotIn("intel-hda", args)
        self.assertNotIn("hda-duplex", args)
        self.assertNotIn("id=snd0", args)

    def test_without_it_the_machine_keeps_its_hda(self):
        for swaps in (None, {}, {"nic": "e1000"}):
            args = devices(swaps)
            self.assertIn("-device intel-hda", args)
            self.assertIn("-device hda-duplex,audiodev=snd0", args)

    def test_the_hda_cannot_be_both_moved_and_taken_away(self):
        with self.assertRaises(lanes.LaneError):
            lanes.plan(["hda=none", "hda-beside-nic", "nic=e1000e"], "/d")

    def test_it_goes_with_the_other_lanes_of_a_pull_row(self):
        p = lanes.plan(["iommu=intel", "usb-kbd", "xhci-stick-pull", "hda=none"], "/d")
        self.assertEqual(p.swaps, {"iommu": "intel", "sound": "none"})
        self.assertIn("id=lane-xhci-stick", " ".join(p.args))
        self.assertIn("id=lane-usb-kbd", " ".join(p.args))


class UsbDataPull(unittest.TestCase):
    def test_the_lane_gives_the_usb_data_disk_an_id(self):
        p = lanes.plan(["usb-data-pull"], "/d")
        self.assertEqual(p.swaps, {"usbdata": "pull"})
        self.assertEqual(p.args, [])
        self.assertEqual(machine.usb_data_disk(p.swaps.get("usbdata") == "pull"),
                         ["-device", "usb-storage,bus=xhci.0,drive=vd0,removable=on,id=lane-usb-data"])

    def test_without_it_the_usb_data_disk_is_as_it_was(self):
        self.assertEqual(machine.usb_data_disk(), ["-device", "usb-storage,bus=xhci.0,drive=vd0,removable=on"])


class UsbStickPull(unittest.TestCase):
    def test_the_lane_gives_the_usb_stick_an_id(self):
        p = lanes.plan(["usb-stick-pull"], "/d")
        self.assertEqual(p.swaps, {"usbstick": "pull"})
        self.assertEqual(p.args, [])
        self.assertEqual(machine.usb_stick("s.img", pull=p.swaps.get("usbstick") == "pull")[3],
                         "usb-storage,bus=xhci.0,drive=usbstick,removable=on,bootindex=0,id=lane-usb-stick")

    def test_without_it_the_usb_stick_is_as_it_was(self):
        self.assertEqual(machine.usb_stick("s.img"),
                         ["-drive", "file=s.img,if=none,id=usbstick,format=raw",
                          "-device", "usb-storage,bus=xhci.0,drive=usbstick,removable=on,bootindex=0"])


if __name__ == "__main__":
    unittest.main()
