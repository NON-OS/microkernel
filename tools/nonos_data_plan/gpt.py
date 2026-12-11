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
"""The partition table of the stick taken off a data disk: its backup lies
inside the data volume, where firmware writes it back at every boot."""

import os
import stat
import struct

SECTOR = 512
GPT_SIGNATURE = b"EFI PART"


def backup_gpt(img):
    """The sectors the primary GPT at LBA 1 says its backup lies in (the
    entries, then the header at its alternate LBA), as [first, end), or None
    when the disk carries no GPT. Firmware that finds the backup damaged
    writes it back there at every boot, whatever was written over it."""
    img.seek(SECTOR)
    header = img.read(SECTOR)
    if len(header) < 92 or header[:8] != GPT_SIGNATURE:
        return None
    alternate, last_usable = struct.unpack_from("<Q8xQ", header, 32)
    count, size = struct.unpack_from("<2I", header, 80)
    entries = (count * size + SECTOR - 1) // SECTOR
    return min(alternate - entries, last_usable + 1), alternate + 1


def clear_gpt(image, first, end):
    """Remove a partition table whose backup lies inside [first, end), the
    data volume and its imports, so no firmware writes it back over them.
    The table of the sealed stick comes along when the store region is copied
    from it, and it says the disk ends at the 384 MiB of the stick, inside the
    volume. Only an image file is changed; a real disk with such a table is
    refused. The protective MBR, the header and the entries go. Whether one
    was removed."""
    with open(image, "r+b") as img:
        backup = backup_gpt(img)
        if backup is None or not (backup[0] < end and first < backup[1]):
            return False
        if stat.S_ISBLK(os.fstat(img.fileno()).st_mode):
            sys.exit(f"{image}: its partition table keeps a backup at LBA {backup[0]} to "
                     f"{backup[1] - 1}, inside the data volume, and firmware would write it "
                     "back over the volume at every boot; refused")
        img.seek(SECTOR)
        header = img.read(SECTOR)
        entries_lba = struct.unpack_from("<Q", header, 72)[0]
        count, size = struct.unpack_from("<2I", header, 80)
        last = max(1, entries_lba + (count * size + SECTOR - 1) // SECTOR - 1)
        img.seek(0)
        img.write(b"\0" * (last + 1) * SECTOR)
        return True
