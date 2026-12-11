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
"""The PT_INTERP of an ELF rewritten in place: the new path, shorter than the
old, written over it and the rest of the segment zeroed, so no offset or
size in the file moves."""

import struct

PT_INTERP = 3


def interp(data):
    """(offset, size) of the PT_INTERP segment in an ELF64 little-endian
    file, or None for anything else."""
    if len(data) < 64 or data[:4] != b"\x7fELF" or data[4] != 2 or data[5] != 1:
        return None
    phoff, = struct.unpack_from("<Q", data, 32)
    phentsize, phnum = struct.unpack_from("<HH", data, 54)
    for i in range(phnum):
        at = phoff + i * phentsize
        if at + 56 > len(data):
            return None
        p_type, = struct.unpack_from("<I", data, at)
        if p_type == PT_INTERP:
            off, = struct.unpack_from("<Q", data, at + 8)
            size, = struct.unpack_from("<Q", data, at + 32)
            return (off, size) if off + size <= len(data) else None
    return None


def rewrite(data, old, new):
    """`data` with its interpreter `old` replaced by `new`, or None when it
    names no interpreter or another one. `new` must fit where `old` was."""
    at = interp(data)
    if at is None:
        return None
    off, size = at
    if data[off:off + size].rstrip(b"\0") != old:
        return None
    if len(new) + 1 > size:
        raise ValueError(f"{new!r} does not fit in {size} bytes")
    out = bytearray(data)
    out[off:off + size] = new + b"\0" * (size - len(new))
    return bytes(out)
