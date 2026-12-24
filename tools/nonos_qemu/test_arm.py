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
"""The aarch64 machine: its command line, and a real start that reaches a frame of 1920x1080 on
the virtio GPU, read back over QMP as tools/nonos-drive reads its shots. Until the guest sets a
mode, QEMU shows its own 640x480 notice, which a loaded host can still be drawing at the first
dump; that notice is not a frame of the guest. Needs qemu-system-aarch64 and edk2 for aarch64."""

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

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from nonos_qemu import arm  # noqa: E402


def qmp(path, command, **arguments):
    """One QMP command after the greeting and qmp_capabilities."""
    with socket.socket(socket.AF_UNIX) as s:
        s.connect(path)
        f = s.makefile("rw")
        f.readline()
        for msg in ({"execute": "qmp_capabilities"}, {"execute": command, "arguments": arguments}):
            f.write(json.dumps(msg) + "\n")
            f.flush()
            while "return" not in (reply := json.loads(f.readline())) and "error" not in reply:
                pass
        return reply


def ppm(path):
    """(width, height, pixels) of a binary PPM as QEMU writes a screendump."""
    data = open(path, "rb").read()
    magic, w, h, depth, pixels = data.split(maxsplit=4)
    assert magic == b"P6" and depth == b"255"
    return int(w), int(h), pixels


class Command(unittest.TestCase):
    def setUp(self):
        self.esp = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.esp)

    def cmd(self):
        return arm.command(self.esp, self.esp, "2G", 4, (1920, 1080), "s.log", True, ["-display", "none"])

    def test_virt_publishes_its_tree_and_the_gpu_takes_the_screen_size(self):
        try:
            c = self.cmd()
        except FileNotFoundError:
            self.skipTest("no edk2 for aarch64 here")
        self.assertIn("virt,gic-version=3,acpi=off,iommu=smmuv3", c)
        self.assertIn("virtio-gpu-pci,xres=1920,yres=1080,disable-legacy=on,iommu_platform=on", c)
        self.assertIn("virtio-tablet-pci,disable-legacy=on,iommu_platform=on", c)
        self.assertIn(f"if=none,id=esp,format=raw,file=fat:rw:{os.path.abspath(self.esp)}", c)
        self.assertIn("virtio-blk-pci,drive=esp,disable-legacy=on,iommu_platform=on", c)

    def test_the_gop_lane_has_a_framebuffer_and_no_gpu(self):
        d = arm.devices("q.sock", (1920, 1080), gop_only=True)
        self.assertEqual(d[:2], ["-device", "ramfb"])
        self.assertFalse([a for a in d if "gpu" in a])
        self.assertIn("virtio-keyboard-pci,disable-legacy=on,iommu_platform=on", d)

    def test_a_lane_this_machine_lacks_is_refused(self):
        why = arm.run(types.SimpleNamespace(tpm=False, lane=["nic=e1000e"]), self.esp, (1920, 1080))
        self.assertIn("one lane, gpu=gop-only", why)

    def test_a_store_disk_goes_behind_the_smmu_and_a_missing_one_is_refused(self):
        store = os.path.join(self.esp, "store.img")
        open(store, "wb").close()
        self.assertEqual(arm.store_disk(store), [
            "-drive", f"if=none,id=store,format=raw,file={os.path.abspath(store)}",
            "-device", "virtio-blk-pci,drive=store,disable-legacy=on,iommu_platform=on"])
        self.assertEqual(arm.store_disk(None), [])
        with self.assertRaises(FileNotFoundError):
            arm.store_disk(os.path.join(self.esp, "missing.img"))

    def test_an_image_that_is_not_a_directory_is_refused(self):
        with self.assertRaises(NotADirectoryError):
            arm.command(os.path.join(self.esp, "nonos.img"), self.esp, "2G", 4, (1920, 1080),
                        "s.log", True, [])

    def test_the_emulator_runs_where_the_host_is_not_arm64(self):
        if os.uname().machine in ("arm64", "aarch64"):
            self.skipTest("an arm64 host runs it natively")
        self.assertEqual(arm.accel()[:2], ["-accel", "tcg,thread=multi,tb-size=1024"])


@unittest.skipUnless(shutil.which("qemu-system-aarch64") and arm.found("AAVMF", arm.CODE_PATHS),
                     "needs qemu-system-aarch64 and edk2 for aarch64")
class FirstFrame(unittest.TestCase):
    def test_the_lane_starts_and_reaches_a_first_frame(self):
        d = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, d)
        os.mkdir(esp := os.path.join(d, "esp"))
        cmd = arm.command(esp, d, "1G", 2, (1920, 1080), os.path.join(d, "serial.log"), True,
                          ["-display", "none"])
        proc = subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        self.addCleanup(proc.wait)
        self.addCleanup(proc.kill)
        sock, shot, deadline = os.path.join(d, "qmp.sock"), os.path.join(d, "shot.ppm"), time.time() + 180
        while time.time() < deadline:
            time.sleep(2)
            self.assertIsNone(proc.poll(), "QEMU left before a first frame")
            if not os.path.exists(sock) or "return" not in qmp(sock, "screendump", filename=shot):
                continue
            w, h, pixels = ppm(shot)
            if (w, h) != (640, 480) and len(set(pixels[i:i + 3] for i in range(0, len(pixels), 3 * 997))) > 1:
                self.assertEqual((w, h), (1920, 1080))
                return
        self.fail("no frame with more than one colour within 180 s")


if __name__ == "__main__":
    unittest.main()
