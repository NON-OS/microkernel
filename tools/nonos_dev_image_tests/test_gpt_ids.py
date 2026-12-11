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
"""The GPT identifiers of the stick: two seals of the same ESP name the disk and
the ESP alike, any change to a file bytes or path names them anew, and
sgdisk is handed both, so its table holds no random GUID."""

import hashlib
import os
import sys
import tempfile
import tracemalloc
import unittest
import uuid
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))

from nonos_seal import gpt_ids  # noqa: E402


def tree(files):
    d = tempfile.mkdtemp()
    for rel, data in files.items():
        os.makedirs(os.path.dirname(os.path.join(d, rel)), exist_ok=True)
        with open(os.path.join(d, rel), "wb") as f:
            f.write(data)
    return d


class GptIds(unittest.TestCase):
    FILES = {"EFI/BOOT/BOOTX64.EFI": b"loader", "EFI/nonos/kernel": b"kernel"}

    def test_the_same_esp_names_the_same_guids(self):
        self.assertEqual(gpt_ids.flags(tree(self.FILES)), gpt_ids.flags(tree(self.FILES)))

    def test_a_changed_byte_or_path_names_new_guids(self):
        base = gpt_ids.flags(tree(self.FILES))
        byte = dict(self.FILES, **{"EFI/nonos/kernel": b"kernel!"})
        moved = {"EFI/BOOT/BOOTX64.EFI": b"loader", "EFI/nonos/kernel2": b"kernel"}
        self.assertNotEqual(gpt_ids.flags(tree(byte)), base)
        self.assertNotEqual(gpt_ids.flags(tree(moved)), base)

    def test_large_esp_file_has_a_bounded_digest_with_the_existing_framing(self):
        chunk = bytes(1 << 20)
        expected = hashlib.sha256(b"kernel\0")
        with tempfile.TemporaryDirectory() as root:
            with (Path(root) / "kernel").open("wb") as stream:
                for _ in range(12):
                    stream.write(chunk)
                    expected.update(chunk)
                stream.write(b"tail")
            expected.update(b"tail\0")
            tracemalloc.start()
            try:
                digest = gpt_ids.digest(root)
                _, peak = tracemalloc.get_traced_memory()
            finally:
                tracemalloc.stop()
        self.assertEqual(digest, expected.hexdigest())
        self.assertLess(peak, 4 << 20)

    def test_sgdisk_gets_a_disk_and_a_partition_guid(self):
        u, disk, little_u, part = gpt_ids.flags(tree(self.FILES))
        self.assertEqual((u, little_u), ("-U", "-u"))
        self.assertTrue(part.startswith("1:"))
        for g in (disk, part[2:]):
            self.assertEqual(uuid.UUID(g).version, 5)
        self.assertNotEqual(disk, part[2:])

    def test_the_partition_guid_follows_the_partition_it_names(self):
        args = gpt_ids.table(tree(self.FILES), 262144, "NONOS-ESP")
        self.assertEqual(args[0], "-o")
        self.assertLess(args.index("-n"), args.index("-u"))
        self.assertEqual(args[args.index("-n") + 1], "1:262144:0")
        self.assertEqual(args[args.index("-u") + 1], gpt_ids.flags(tree(self.FILES))[3])


if __name__ == "__main__":
    unittest.main()
