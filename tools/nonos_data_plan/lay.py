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

import errno
import os

SECTOR = 512


def lay(img, path, lba, size):
    """Write exactly `size` bytes from `path` at `lba` of the open image.

    Use copy_file_range when available to share blocks or copy in the kernel.
    Resume a short or refused kernel copy with bounded reads. Propagate a
    short source or write error to the caller.
    """
    copy_range = getattr(os, "copy_file_range", None)
    start = lba * SECTOR
    img.flush()
    with open(path, "rb") as src:
        done = 0
        while copy_range is not None and done < size:
            try:
                copied = copy_range(src.fileno(), img.fileno(), size - done, done, start + done)
            except OSError:
                break
            if copied == 0:
                break
            done += copied
        img.seek(start + done)
        src.seek(done)
        while done < size:
            chunk = src.read(min(1 << 20, size - done))
            if not chunk:
                raise OSError(errno.EIO, "import ended before its planned size", path)
            if img.write(chunk) != len(chunk):
                raise OSError(errno.EIO, "short write to the image", img.name)
            done += len(chunk)
