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
"""The stick a USB cell boots from, laid out as the sealed stick is
(mk/21-usb-image.mk): the store at LBA 256 of 512 bytes, as the matrix disk
image already holds it, and the ESP of the cell from 128 MiB, under a GPT
whose GUIDs are named by the ESP files (tools/nonos_seal/gpt_ids.py). The
kernel asks a stick only when the loader came through USB
(src/hardware/block_device/boot_rule.rs), so the cell boots from it, and
the ESP of a stick of 4096-byte blocks is laid out in its own blocks: the
firmware reads the table in the block size the stick gives."""

import os
import shutil
import struct
import subprocess
import sys
import uuid
import zlib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "tools"))

from nonos_seal import gpt_ids  # noqa: E402
from nonos_seal.media import ESP_MB, usb_size_mb  # noqa: E402

ESP_START = ESP_MB << 20
ENTRIES, ENTRY_LEN = 128, 128
ESP_TYPE = uuid.UUID("c12a7328-f81f-11d2-ba4b-00a0c93ec93b")
NAME = "NONOS-ESP"
# The FAT serial and the dates of the sealed stick.
CLOCK = {"TZ": "UTC", "SOURCE_DATE_EPOCH": "1767225600"}


def table_blocks(block):
    """The blocks the partition entries take."""
    return -(-ENTRIES * ENTRY_LEN // block)


def tables(total, block, disk, part, first):
    """(primary, backup): the protective MBR, header and entries for LBA 0
    on, and the entries and header that end the disk, for one ESP from
    block `first` to the last usable block of a disk of `total` blocks."""
    n = table_blocks(block)
    first_usable, last_usable = 2 + n, total - 2 - n
    if not first_usable <= first <= last_usable:
        raise ValueError(f"the ESP at block {first} is outside the usable blocks {first_usable}..{last_usable}")
    name = NAME.encode("utf-16-le").ljust(72, b"\0")
    entry = ESP_TYPE.bytes_le + part.bytes_le + struct.pack("<QQQ", first, last_usable, 0) + name
    entries = entry.ljust(ENTRIES * ENTRY_LEN, b"\0")
    entries_crc = zlib.crc32(entries)

    def header(mine, other, at):
        fields = struct.pack("<8sIII4xQQQQ16sQIII", b"EFI PART", 0x00010000, 92, 0, mine, other,
                             first_usable, last_usable, disk.bytes_le, at, ENTRIES, ENTRY_LEN, entries_crc)
        fields = fields[:16] + struct.pack("<I", zlib.crc32(fields)) + fields[20:]
        return fields.ljust(block, b"\0")

    mbr = bytearray(block)
    mbr[446:462] = struct.pack("<B3sB3sII", 0, b"\x00\x02\x00", 0xEE, b"\xff\xff\xff", 1,
                               min(total - 1, 0xFFFFFFFF))
    mbr[510:512] = b"\x55\xaa"
    primary = bytes(mbr) + header(1, total - 1, 2) + entries.ljust(n * block, b"\0")
    backup = entries.ljust(n * block, b"\0") + header(total - 1, 1, total - 1 - n)
    return primary, backup


def make(disk_image, esp_root, out, block, run=subprocess.run):
    """Writes the stick to `out`: `disk_image` (its store already at LBA 256)
    with a GPT and the ESP of `esp_root` from 128 MiB, in `block`-byte
    blocks. `run` runs mtools, as the sealed stick is filled."""
    if os.path.getsize(disk_image) > ESP_START:
        raise ValueError(f"{disk_image} reaches past {ESP_MB} MiB, where the ESP of the stick starts")
    if os.path.abspath(disk_image) != os.path.abspath(out):
        shutil.copyfile(disk_image, out)
    size = usb_size_mb(esp_root) << 20
    with open(out, "r+b") as f:
        if any(f.read(2 * block + table_blocks(block) * block)):
            raise ValueError(f"{disk_image} holds data where the partition table goes")
        f.truncate(size)
        _, disk, _, part = gpt_ids.flags(esp_root)
        primary, backup = tables(size // block, block, uuid.UUID(disk), uuid.UUID(part.split(":", 1)[1]),
                                 ESP_START // block)
        f.seek(0)
        f.write(primary)
        f.seek(size - len(backup))
        f.write(backup)
    volume = f"{out}@@{ESP_START}"
    env = dict(os.environ, **CLOCK)
    sector = [] if block == 512 else ["-S", str(block.bit_length() - 8)]
    tool = Path(__file__).resolve().parents[2] / "tools" / "nonos-fat-fill"
    startup = os.path.join(esp_root, "startup.nsh")
    cmds = [["mformat", "-i", volume, "-N", "4e4f4e4f", *sector, "-F", "::"],
            [sys.executable, str(tool), "--image", volume, "--to", "::/EFI", os.path.join(esp_root, "EFI")]]
    if os.path.exists(startup):
        cmds.append(["mcopy", "-i", volume, "-m", startup, "::/"])
    for cmd in cmds:
        done = run(cmd, env=env)
        if done.returncode != 0:
            raise RuntimeError(f"stick: {' '.join(cmd)} failed")
    return out
