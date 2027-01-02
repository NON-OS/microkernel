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
"""The usb lane of the aarch64 machine (arm_usb.py): the xHCI controller with
the keyboard and the tablet on it in place of the virtio pair, and a disk image
booted as a stick whose image stays when the stick is pulled. Needs edk2 for
aarch64, and QEMU for the pull."""

import json
import os
import shutil
import socket
import subprocess
import sys
import tempfile
import time
import types
import unittest

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

from nonos_qemu import arm, arm_usb  # noqa: E402


class Usb(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.dir)
        self.image = os.path.join(self.dir, "stick,1.img")
        with open(self.image, "wb") as f:
            f.truncate(1 << 20)

    def test_the_keys_are_on_the_controller_and_no_virtio_pair_is_left(self):
        d = arm.devices("q.sock", (1280, 800), usb=True)
        self.assertEqual([a.split(",")[0] for a in d if "kbd" in a or "tablet" in a or "keyboard" in a],
                         ["usb-kbd", "usb-tablet"])
        self.assertFalse([a for a in arm.devices("q.sock", (1280, 800)) if "usb" in a], "without the lane none is")

    def test_a_directory_stays_on_virtio_and_a_file_is_the_stick(self):
        self.assertIn("virtio-blk-pci,drive=esp,disable-legacy=on,iommu_platform=on", arm_usb.boot_disk(self.dir, True))
        node, device = arm_usb.boot_disk(self.image, True)[1::2]
        self.assertTrue(node.endswith("stick,,1.img"), node)
        self.assertEqual(device, arm_usb.STICK + ",bootindex=0")
        with self.assertRaises(NotADirectoryError):
            arm_usb.boot_disk(self.image, False)
        with self.assertRaises(NotADirectoryError):
            arm_usb.boot_disk(self.image + ".missing", True)

    def test_a_lane_beside_it_is_refused(self):
        why = arm.run(types.SimpleNamespace(tpm=False, lane=["usb", "emmc"]), self.dir, (1280, 800))
        self.assertIn("beside usb", why)

    @unittest.skipUnless(shutil.which("qemu-system-aarch64") and arm.found("AAVMF", arm.CODE_PATHS),
                         "needs qemu-system-aarch64 and edk2 for aarch64")
    def test_the_stick_is_pulled_and_plugged_back_in(self):
        cmd = arm.command(self.image, self.dir, "256M", 1, (1280, 800), os.path.join(self.dir, "serial.log"), True,
                          ["-display", "none", "-S"], usb=True)
        proc = subprocess.Popen(cmd)
        self.addCleanup(proc.wait)
        self.addCleanup(proc.kill)
        path, deadline = os.path.join(self.dir, "qmp.sock"), time.time() + 60
        while not os.path.exists(path):
            self.assertIsNone(proc.poll(), "QEMU refused the machine")
            self.assertLess(time.time(), deadline)
            time.sleep(0.2)
        with socket.socket(socket.AF_UNIX) as s:
            s.settimeout(60)
            deadline = time.time() + 60
            s.connect(path)
            f = s.makefile("rw")
            f.readline()
            props = dict(p.split("=") for p in arm_usb.STICK.split(",")[1:])
            for name, args in (("qmp_capabilities", {}), ("device_del", {"id": "lane-usb-stick"}),
                               ("device_add", {**props, "driver": "usb-storage", "removable": True})):
                f.write(json.dumps({"execute": name, "arguments": args}) + "\n")
                f.flush()
                # QEMU answers before it lets go of the stick, and says so by this event.
                wanted = {"return", "DEVICE_DELETED"} if name == "device_del" else {"return"}
                while wanted:
                    self.assertLess(time.time(), deadline, name)
                    reply = json.loads(f.readline())
                    self.assertNotIn("error", reply, name)
                    wanted -= {*reply, reply.get("event")}


if __name__ == "__main__":
    unittest.main()
