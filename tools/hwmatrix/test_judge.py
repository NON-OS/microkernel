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

"""judge() over every combination of the facts it reads: a pass needs all
of them good, and each bad one is named by its own code."""

import itertools
import unittest

from hwmatrix import judge as j

LOADER = "NONOS loader\n"
DENIED = "BdsDxe: failed to load Boot0001 \"UEFI QEMU HARDDISK\" from PciRoot(0x0): Access Denied\n"
PANIC = "[PANIC] something\n"
SPAWN = "[INIT] capsule spawn incomplete\n"
DEVICE = "nvme: serving controller\n"
OUTS = {"ok": "", "stopped": "QEMU stopped (exit 1) before the boot finished",
        "timeout": "not on the serial console after 1800s: \\[ATTACK-FAULT\\]",
        "spawn": "the serial console says [INIT] capsule spawn incomplete"}


class Judge(unittest.TestCase):
    def test_every_combination(self):
        for loader, denied, panic, spawn, device, rc, out, checker in itertools.product(
                (0, 1), (0, 1), (0, 1), (0, 1), (0, 1), (0, 1), OUTS, (0, 1, 2)):
            log = LOADER * loader + DENIED * denied + PANIC * panic + SPAWN * spawn + DEVICE * device
            status, bad = j.judge(rc, OUTS[out], log, checker, ("nvme: serving controller",))
            codes = [c for c, _ in bad]
            good = loader and not denied and not panic and not spawn and device and rc == 0 and checker == 0
            self.assertEqual(status == j.PASS, bool(good), (log, rc, out, checker, codes))
            self.assertEqual(j.FIRMWARE_REFUSED in codes, bool(denied))
            self.assertEqual(j.NO_LOADER in codes, not loader and not denied)
            self.assertEqual(j.PANIC in codes, bool(panic))
            self.assertEqual(j.SELFTEST in codes, checker != 0)
            self.assertEqual(j.DEVICE in codes, not device)
            self.assertTrue(set(codes) <= set(j.CODES))
            self.assertEqual(len(codes), len(set(codes)), codes)
            if rc != 0:
                self.assertTrue({j.QEMU_EXIT, j.TIMEOUT, j.SPAWN} & set(codes))

    def test_a_run_stopped_at_the_firmware_menu(self):
        out = "launcher output\n" + j.STOPPED + "\n"
        status, bad = j.judge(None, out, DENIED, 2, ())
        self.assertEqual(status, j.FAIL)
        self.assertEqual([c for c, _ in bad], [j.FIRMWARE_REFUSED, j.SELFTEST])
        self.assertIsNone(j.launcher_ending(out))

    def test_a_driver_the_image_never_started(self):
        log = LOADER + "[SPAWN] name=driver.virtio_net0 pid=0x1\n"
        for spawn, want in (((), []), (("driver.virtio_net0",), []), (("driver.e1000_0",), [j.NOT_IN_IMAGE])):
            _, bad = j.judge(0, "", log, 0, (), spawn)
            self.assertEqual([c for c, _ in bad], want, spawn)

    def test_an_arch_row(self):
        gic = "[GIC] v3, distributor 0x8000000\n"
        self.assertEqual(j.judge_arch(0, "", gic, ("[GIC] v3, distributor",)), (j.PASS, []))
        status, bad = j.judge_arch(1, "cell core FAILED\n", gic, ())
        self.assertEqual((status, [c for c, _ in bad]), (j.FAIL, [j.SELFTEST]))
        _, bad = j.judge_arch(0, "", "[NONOS] Core ready\n", ("[KSEC] 4/4 sections mapped as declared",))
        self.assertEqual([c for c, _ in bad], [j.DEVICE])

    def test_launcher_endings(self):
        self.assertEqual(j.launcher_ending(OUTS["stopped"]), j.QEMU_EXIT)
        self.assertEqual(j.launcher_ending(OUTS["timeout"]), j.TIMEOUT)
        self.assertEqual(j.launcher_ending(OUTS["spawn"]), j.SPAWN)
        self.assertEqual(j.launcher_ending("Traceback"), j.QEMU_EXIT)


if __name__ == "__main__":
    unittest.main()
