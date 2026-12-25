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

"""disk_rate: each disk is booted on each CPU count with its own lane, the
store-read line of vfs is read as the vfs source says it, a read too quick
to time has no rate, and the table names what was not read."""

import re
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from nonos_drive import disk_rate  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
RATE = ROOT / "userland/capsule_vfs/src/blk/load/rate.rs"


class Machines(unittest.TestCase):
    def test_every_disk_on_every_cpu_count(self):
        m = disk_rate.machines()
        self.assertEqual(len(m), 6)
        self.assertIn(("nvme", 1, ["--smp", "1", "--lane", "data=nvme"]), m)
        self.assertIn(("ahci", 8, ["--smp", "8", "--lane", "data=ahci"]), m)
        self.assertIn(("virtio-blk", 8, ["--smp", "8"]), m)

    def test_the_data_lanes_exist_in_nonos_qemu(self):
        lanes = (ROOT / "tools/nonos_qemu/lane_devices.py").read_text()
        for args in disk_rate.DISKS.values():
            if args:
                self.assertIn(f'"{args[1]}"', lanes)


class Line(unittest.TestCase):
    def test_the_line_as_vfs_says_it(self):
        lines = ["[VFSD] packages staged",
                 "[VFSD] store read at boot: 10240 KiB in 320 requests, 500 ms reading, 20480 KiB/s"]
        self.assertEqual(disk_rate.read_rate(lines), (10240, 320, 500, 20480))

    def test_a_read_too_quick_to_time_has_no_rate(self):
        line = "[VFSD] store read at boot: 4 KiB in 1 requests, too quick to time"
        self.assertEqual(disk_rate.read_rate([line]), (4, 1, None, None))

    def test_a_timed_line_says_where_a_request_s_time_went(self):
        line = ("[VFSD] store read at boot: 1024 KiB in 2 requests, 1 ms reading, 1024000 KiB/s; a "
                "request 350 us in the kernel and driver (longest 600 us, 1 over 0.5 ms), 150 us in vfs")
        self.assertEqual(disk_rate.read_rate([line]), (1024, 2, 1, 1024000))
        self.assertEqual(disk_rate.split([line]), (350, 600, 1, 150))
        untimed = "[VFSD] store read at boot: 10240 KiB in 320 requests, 500 ms reading, 20480 KiB/s"
        self.assertIsNone(disk_rate.split([untimed]))
        self.assertIsNone(disk_rate.split(["nothing"]))

    def test_the_line_parsed_is_the_one_vfs_says(self):
        rs = (ROOT / "userland/fs_proofs/src/vfs_disk/tests_rate.rs").read_text()
        said = rs.split('quick.line(),\n        "')[1].split('"\n    );')[0].replace("\\\n         ", "")
        self.assertEqual(disk_rate.split([said.replace("\\n", "")]), (350, 600, 1, 150))

    def test_no_line_is_none(self):
        self.assertIsNone(disk_rate.read_rate(["[VFSD] packages staged"]))

    def test_the_vfs_source_says_the_words_it_reads(self):
        text = re.sub(r"\\\n\s*", "", RATE.read_text())
        self.assertIn("[VFSD] store read at boot: {kib} KiB in {} requests, {} ms reading, {rate} KiB/s", text)
        self.assertIn("[VFSD] store read at boot: {kib} KiB in {} requests, too quick to time", text)


class Table(unittest.TestCase):
    def test_a_row_per_disk_read_and_what_was_not(self):
        rows = disk_rate.table({("virtio-blk", 1): (1, 1, 10, 100), ("virtio-blk", 8): None,
                                ("nvme", 1): (1, 1, None, None)})
        self.assertTrue(rows[0].startswith("disk"))
        text = "\n".join(rows)
        self.assertIn("100 KiB/s", text)
        self.assertIn("not read", text)
        self.assertIn("too quick", text)
        self.assertNotIn("ahci", text, "a disk with nothing read is left out")


if __name__ == "__main__":
    unittest.main()
