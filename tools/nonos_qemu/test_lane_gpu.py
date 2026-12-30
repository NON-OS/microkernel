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

"""The display lanes that take the virtio GPU's place. Nothing here starts
QEMU."""

import os
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from nonos_qemu import lanes, machine  # noqa: E402


class GpuLanes(unittest.TestCase):
    def test_each_display_lane_is_the_one_display(self):
        plain = machine.devices("nat", "/s", None)
        for lane, model in (("gpu=bga", "VGA"), ("gpu=gop-only", "ramfb"), ("vmware-svga", "vmware-svga")):
            swapped = machine.devices("nat", "/s", None, lanes.plan([lane], "/d").swaps)
            self.assertEqual([a for a in swapped if a not in plain], [model], lane)
            self.assertFalse(any(a.startswith("virtio-vga") for a in swapped), lane)
        with self.assertRaises(lanes.LaneError):
            lanes.plan(["gpu=bga", "gpu=gop-only"], "/d")
        with self.assertRaises(lanes.LaneError):
            lanes.plan(["gpu=bga", "vmware-svga"], "/d")

    def test_every_display_lane_turns_off_the_vga_q35_adds(self):
        """q35 adds a standard VGA, the Bochs card driver.bga takes, unless
        -vga none is given or a VGA-class device is named; ramfb and
        bochs-display are not, so a gop-only machine had a card to drive."""
        for lane in (None, "gpu=gop-only", "bochs-display", "gpu=bga", "vmware-svga", "gpu=none"):
            swaps = lanes.plan([lane], "/d").swaps if lane else None
            args = machine.devices("nat", "/s", None, swaps)
            self.assertEqual(args[:2], ["-vga", "none"], lane)
        gop = machine.devices("nat", "/s", None, lanes.plan(["gpu=gop-only"], "/d").swaps)
        shown = [a for n, a in enumerate(gop) if n and gop[n - 1] == "-device"]
        self.assertEqual([a for a in shown if a in ("VGA", "ramfb") or "vga" in a], ["ramfb"])

    def test_the_no_display_lane_has_no_display_device(self):
        plain = machine.devices("nat", "/s", None)
        none = machine.devices("nat", "/s", None, lanes.plan(["gpu=none"], "/d").swaps)
        self.assertEqual([a for a in plain if a not in none], [plain[3]])
        self.assertTrue(plain[3].startswith("virtio-vga"))
        # Without -vga none, q35 adds a standard VGA of its own when no display
        # device is named, and the firmware hands its framebuffer over.
        self.assertEqual(none[:2], ["-vga", "none"])
        self.assertFalse(any(m in a for a in none[2:] for m in ("vga", "ramfb", "svga", "bochs")), none)
        with self.assertRaises(lanes.LaneError):
            lanes.plan(["gpu=none", "gpu=gop-only"], "/d")

    def test_a_sized_virtio_lane_is_the_virtio_gpu_at_its_size(self):
        plain = machine.devices("nat", "/s", None)
        swapped = machine.devices("nat", "/s", None, lanes.plan(["gpu=virtio-1280x800"], "/d").swaps)
        self.assertEqual([a for a in swapped if a not in plain],
                         ["virtio-vga,vectors=0,edid=on,xres=1280,yres=800"])
        self.assertEqual(len(swapped), len(plain))
        with self.assertRaises(lanes.LaneError):
            lanes.plan(["gpu=virtio-1280x800", "gpu=bga"], "/d")
        with self.assertRaises(lanes.LaneError):
            lanes.plan(["gpu=virtio-1280x801"], "/d")
        small = machine.devices("nat", "/s", None, lanes.plan(["gpu=virtio-640x480"], "/d").swaps)
        self.assertIn("virtio-vga,vectors=0,edid=on,xres=640,yres=480", small)

    def test_the_small_panel_lane_is_the_virtio_gpu_at_1024x768(self):
        swapped = machine.devices("nat", "/s", None, lanes.plan(["gpu=1024x768"], "/d").swaps)
        gpus = [a for a in swapped if a.startswith("virtio-vga")]
        self.assertEqual(gpus, ["virtio-vga,vectors=0,edid=on,xres=1024,yres=768"])


if __name__ == "__main__":
    unittest.main()
