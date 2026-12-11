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
"""What a process does through a handle it holds: read, write and seek,
the positioned read and write that leave the offset alone, the lock, and
the close. A write that grows a file a client made is held to the bytes
the store lets its clients keep."""

import os
import struct

from . import wire
from .handles import EXCLUSIVE

MAX_DATA = 65536


def write(handles, h, data, offset=None):
    if not h.writable:
        return wire.EACCES
    at = offset
    if at is None:
        at = os.lseek(h.fd, 0, os.SEEK_END if h.append else os.SEEK_CUR)
    if not handles.budget.resize(h.file, at + len(data), grow_only=True):
        return wire.ENOSPC
    return struct.pack("<I", os.write(h.fd, data) if offset is None else os.pwrite(h.fd, data, at))


def serve(handles, op, h, rest):
    """The reply body of a handle operation, or its status."""
    if op == wire.CLOSE:
        handles.close(h)
    elif op == wire.READ and len(rest) >= 4:
        return os.read(h.fd, min(struct.unpack_from("<I", rest)[0], MAX_DATA))
    elif op == wire.WRITE:
        return write(handles, h, rest)
    elif op == wire.SEEK and len(rest) >= 9 and rest[0] <= 2:
        offset = struct.unpack_from("<q", rest, 1)[0]
        try:
            return struct.pack("<Q", os.lseek(h.fd, offset, rest[0]))
        except OSError:
            return wire.EINVAL
    elif op == wire.PREAD and len(rest) >= 12:
        n, offset = struct.unpack_from("<IQ", rest)
        return os.pread(h.fd, min(n, MAX_DATA), offset)
    elif op == wire.PWRITE and len(rest) >= 8:
        return write(handles, h, rest[8:], struct.unpack_from("<Q", rest)[0])
    elif op == wire.LOCK and len(rest) == 1 and rest[0] <= EXCLUSIVE:
        return handles.lock(h, rest[0])
    else:
        return wire.EINVAL
    return b""
