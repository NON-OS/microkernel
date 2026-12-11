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

"""The table: every row is the baseline changed on its own axis alone, the
the axes of mission are all there, and every row is a command the launcher takes."""

import shlex
import unittest

from hwmatrix import arch, launch
from hwmatrix.row import AXES
from hwmatrix.rows import BASELINE, ROWS, select
from nonos_qemu import lanes

# Which Row fields each axis may change (expect and covers follow the axis).
AXIS_FIELDS = {"cpu": {"cpu"}, "firmware": {"firmware"}, "memory": {"mem_gb"}, "smp": {"smp"},
               "device": {"lanes", "tpm", "nvme", "sata", "image", "usb_data", "stick_usb"}, "baseline": set(),
               "arch": {"arch", "machine", "cpu", "firmware", "mem_gb", "image"}}
FREE = {"name", "axis", "expect", "covers", "spawn"}
DEVICES = {"nvme", "ahci", "virtio-blk", "virtio-net", "e1000", "e1000e", "rtl8139", "qemu-xhci",
           "usb-storage", "intel-hda", "tpm-crb", "tpm-tis"}


class Table(unittest.TestCase):
    def test_names_unique(self):
        self.assertEqual(len({r.name for r in ROWS}), len(ROWS))

    def test_one_axis_each(self):
        for row in ROWS:
            self.assertIn(row.axis, AXES)
            changed = {f for f in row.__dataclass_fields__ if getattr(row, f) != getattr(BASELINE, f)} - FREE
            self.assertTrue(changed <= AXIS_FIELDS[row.axis], (row.name, changed))
            self.assertEqual(bool(changed), row.axis != "baseline", row.name)

    def test_mission_axes(self):
        self.assertTrue({"qemu64", "Skylake-Client", "Icelake-Server", "SapphireRapids", "EPYC"}
                        <= {r.cpu for r in ROWS})
        self.assertTrue({2, 4, 8, 16, 32} <= {r.mem_gb for r in ROWS})
        self.assertTrue({1, 2, 4, 8} <= {r.smp for r in ROWS})
        self.assertTrue({"x86_64", "aarch64", "riscv64"} <= {r.arch for r in ROWS})
        self.assertTrue({"ovmf", "ovmf-secboot-ms"} <= {r.firmware for r in ROWS})
        self.assertTrue(DEVICES <= {d for r in ROWS for d in r.covers})

    def test_arch_rows_run_their_boot_check(self):
        arch_rows = [r for r in ROWS if r.arch != "x86_64"]
        self.assertEqual({(r.arch, r.machine) for r in arch_rows},
                         {("aarch64", "virt,gic-version=2"), ("aarch64", "virt,gic-version=3"), ("riscv64", "virt")})
        for row in arch_rows:
            argv = arch.argv(row, "k.elf", "s.log", 60)
            self.assertEqual(argv[1], arch.CHECKS[row.arch])
            self.assertEqual(argv[argv.index("--log") + 1], "s.log")
            if row.arch == "aarch64":
                self.assertEqual(argv[argv.index("--gic") + 1], row.machine[-1])
                self.assertEqual(argv[argv.index("--cell") + 1], "core")

    def test_launcher_takes_every_row(self):
        for row in (r for r in ROWS if r.arch == "x86_64"):
            for lane in row.lanes:
                self.assertIn(lane, lanes.NAMES, row.name)
            argv = launch.argv(row, "img", "serial.log", 60)
            self.assertEqual(argv[argv.index("--smp") + 1], str(row.smp))
            self.assertEqual(argv[argv.index("--mem") + 1], f"{row.mem_gb}G")
            self.assertEqual("--tpm" in argv, row.tpm)
            self.assertEqual("--install-target" in argv, row.nvme)
            self.assertEqual("--usb-data" in argv, row.usb_data)
            self.assertEqual("--stick" in argv and "--usb" in argv, row.stick_usb)
            self.assertEqual(launch.UNTIL in argv, row.attack)
            words = shlex.split(launch.environment(row, "sata.img", base={})["NONOS_QEMU_EXTRA"])
            self.assertEqual("-cpu" in words, bool(row.cpu))
            self.assertEqual("ide-hd,bus=ide.1,drive=hwm-sata" in words, row.sata)
            backed = shlex.split(launch.environment(row, "s.img", base={}, ram_file="r.ram")["NONOS_QEMU_EXTRA"])
            self.assertIn(f"memory-backend-file,id=hwm-ram,size={row.mem_gb}G,mem-path=r.ram,share=on", backed)
            self.assertEqual(backed[backed.index("memory-backend=hwm-ram") - 1], "-machine")

    def test_select(self):
        self.assertEqual(select([]), ROWS)
        self.assertEqual([r.name for r in select(["x86-smp-2", "x86-baseline"])], ["x86-baseline", "x86-smp-2"])
        with self.assertRaises(SystemExit):
            select(["x86-nope"])

    def test_qemu_line(self):
        self.assertEqual(launch.qemu_line("note\nqemu-system-x86_64 -m 4G\nmore"), "qemu-system-x86_64 -m 4G")
        self.assertEqual(launch.qemu_line("no qemu here"), "")


if __name__ == "__main__":
    unittest.main()
