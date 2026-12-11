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
"""A file laid into a disk image at an LBA, its blocks shared with the
image where the filesystem allows."""

import os

SECTOR = 512


def lay(img, path, lba, size):
    """the bytes of `path` at `lba` of the open image. copy_file_range lets the
    kernel share the blocks of the file with the image where its filesystem can
    (XFS with reflink, btrfs: no new blocks for a 42 GB model) and copy in
    the kernel elsewhere; a kernel that refuses it gets plain reads."""
    img.flush()
    with open(path, "rb") as src:
        done = 0
        try:
            while done < size:
                n = os.copy_file_range(src.fileno(), img.fileno(), size - done,
                                       done, lba * SECTOR + done)
                if n == 0:
                    break
                done += n
        except OSError:
            pass
        img.seek(lba * SECTOR + done)
        src.seek(done)
        while chunk := src.read(1 << 20):
            img.write(chunk)
