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
"""Two FAT volumes made by mtools as the seal makes the ESP, one field apart,
and the line image-twice prints for each: the file and the field, never only
the block. A volume whose cluster chain loops is refused, not walked."""

import os
import struct
import subprocess
import tempfile
import time
import unittest
from pathlib import Path

from nonos_image_twice import diff, fat

EPOCH = 1767225600


def volume(work, name, files, epoch=EPOCH, serial="4e4f4e4f", fat32=True, mib=None, sectors_per_cluster=None):
    """The bytes of a fresh volume holding `files` ({path: bytes}), every date
    taken from `epoch` as SOURCE_DATE_EPOCH gives it to mtools."""
    img, src = Path(work) / f"{name}.img", Path(work) / name
    env = dict(os.environ, SOURCE_DATE_EPOCH=str(epoch), TZ="UTC", MTOOLS_SKIP_CHECK="1")
    for rel, body in files.items():
        (src / rel).parent.mkdir(parents=True, exist_ok=True)
        (src / rel).write_bytes(body)
    subprocess.run(["find", src, "-exec", "touch", "-h", "-d", f"@{epoch}", "{}", "+"], check=True)
    size = mib or (40 if fat32 else 4)
    subprocess.run(["dd", "if=/dev/zero", f"of={img}", "bs=1M", f"count={size}", "status=none"], check=True)
    spc = ["-c", str(sectors_per_cluster)] if sectors_per_cluster else []
    subprocess.run(["mformat", "-i", img, "-N", serial, *(["-F"] if fat32 else []), *spc, "::"], env=env, check=True)
    subprocess.run(["mcopy", "-s", "-m", "-i", img, *sorted(map(str, src.iterdir())), "::/"], env=env, check=True)
    return img.read_bytes()


ESP = {"EFI/BOOT/BOOTX64.EFI": b"loader\n" * 900, "EFI/nonos/kernel.bin": b"kernel\n" * 3000,
       "startup.nsh": b"fs0:\\efi\\boot\\bootx64.efi\n"}


class DiffTests(unittest.TestCase):
    def setUp(self):
        self.work = tempfile.TemporaryDirectory()
        self.base = volume(self.work.name, "a", ESP)

    def tearDown(self):
        self.work.cleanup()

    def other(self, files=ESP, **kw):
        return volume(self.work.name, "b", files, **kw)

    def test_one_volume_made_twice_is_the_same_bytes(self):
        self.assertEqual(diff.lines(self.base, self.other()), [])

    def test_every_file_is_read_back_by_its_long_name(self):
        got = fat.files(self.base)
        self.assertEqual(got["/EFI/nonos/kernel.bin"][1], len(ESP["EFI/nonos/kernel.bin"]))
        self.assertIsNone(got["/EFI/nonos"][0])

    def test_a_changed_byte_names_the_file_and_its_contents(self):
        files = dict(ESP, **{"EFI/nonos/kernel.bin": b"kernel\n" * 2999 + b"kernel?"})
        self.assertEqual(diff.lines(self.base, self.other(files)), ["/EFI/nonos/kernel.bin: contents"])

    def test_the_build_clock_names_each_timestamp(self):
        got = diff.lines(self.base, self.other(epoch=EPOCH + 86400))
        self.assertIn("/startup.nsh: created, written, accessed", got)

    def test_a_file_in_one_build_alone_is_named(self):
        files = dict(ESP, **{"EFI/nonos/extra.bin": b"x"})
        self.assertEqual(diff.lines(self.base, self.other(files)),
                         ["/EFI/nonos/extra.bin: only in the second build"])

    def test_a_volume_serial_is_no_file(self):
        self.assertEqual(diff.lines(self.base, self.other(serial="12345678")),
                         ["every file matches: the boot sector, a FAT or free space differs"])

    def test_fat16_reads_as_fat32_does(self):
        a = volume(self.work.name, "c", ESP, fat32=False)
        b = volume(self.work.name, "d", dict(ESP, **{"startup.nsh": b"exit\n"}), fat32=False)
        self.assertEqual(diff.lines(a, b), ["/startup.nsh: contents, size"])

    def test_a_file_of_many_clusters_is_read_in_time(self):
        body = bytes(range(256)) * (32 << 12)
        big = volume(self.work.name, "e", {"EFI/nonos/kernel.bin": body}, mib=96, sectors_per_cluster=1)
        start = time.monotonic()
        got = fat.files(big)["/EFI/nonos/kernel.bin"]
        self.assertLess(time.monotonic() - start, 30)
        self.assertEqual(got[1], len(body))

    def test_a_looping_cluster_chain_is_refused(self):
        v = fat.Volume(self.base)
        first = struct.unpack_from("<I", self.base, 44)[0]
        broken = bytearray(self.base)
        struct.pack_into("<I", broken, v.fat + 4 * first, first)
        with self.assertRaises(fat.FatError):
            fat.files(bytes(broken))
        self.assertTrue(diff.lines(self.base, bytes(broken))[0].startswith("not a FAT volume"))


if __name__ == "__main__":
    unittest.main()
