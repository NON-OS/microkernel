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
"""Whether the data volume on an installed disk keeps names in the clear.
The kernel says where the volume lies (`[DATA] volume open: N sectors at
LBA X`, src/fs/blockfs_volume/opened.rs); only that span of the disk is
searched, since the system image elsewhere on the same disk holds the
same names inside the binaries that use them."""

import re

OPENED = re.compile(r"\[DATA\] volume open: (\d+) sectors at LBA (\d+)")
SECTOR = 512
# Read in 4 MiB pieces, each overlapping the last by a needle.
PIECE = 4 << 20


def volume_span(text):
    """(first LBA, sectors) of the volume the boot opened, or None."""
    m = OPENED.search(text)
    return (int(m.group(2)), int(m.group(1))) if m else None


def search(disk, span, needles):
    """Each needle found inside the span, with its byte offset on the disk,
    and how many bytes of the span were not zero."""
    first, sectors = span
    start, end = first * SECTOR, (first + sectors) * SECTOR
    longest = max(len(n) for n in needles)
    found, nonzero = {}, 0
    with open(disk, "rb") as f:
        f.seek(0, 2)
        if end > f.tell():
            raise ValueError(f"the volume ends at byte {end}, past the disk ({f.tell()})")
        at, tail = start, b""
        while at < end:
            f.seek(at)
            piece = f.read(min(PIECE, end - at))
            nonzero += len(piece) - piece.count(0)
            hay = tail + piece
            for n in needles:
                i = hay.find(n)
                if i >= 0 and n not in found:
                    found[n] = at - len(tail) + i
            tail, at = hay[-(longest - 1):] if longest > 1 else b"", at + len(piece)
    return found, nonzero
