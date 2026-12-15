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
"""The frames of the file service (userland/capsule_vfs/src/protocol): a
request is a 20 byte header and a payload that starts with the pid
of the caller; a reply is the same header, a status and a body."""

import struct

MAGIC, VERSION, HEADER = 0x4E4F5646, 1, 20
MAX_PAYLOAD = 65536

OPEN, CLOSE, READ, WRITE, STAT, LIST = 1, 2, 3, 4, 5, 6
MKDIR, UNLINK, RENAME, RMDIR, TRUNCATE, CHMOD, SEEK = 8, 9, 10, 11, 13, 15, 16
DIRSTAT, SETTIMES, LOCK, PREAD, PWRITE = 22, 27, 28, 29, 30

ENOENT, EIO, EBADF, EAGAIN, EACCES, EEXIST = -2, -5, -9, -11, -13, -17
ENOTDIR, EISDIR, EINVAL, ENOSPC, ENOTEMPTY = -20, -21, -22, -28, -39


class Malformed(Exception):
    """A frame the service does not decode; it answers nothing to it."""


def request(frame):
    """(op, flags, request id, payload) of a request frame."""
    if len(frame) < HEADER:
        raise Malformed("short")
    magic, version, op, flags, _, rid, length = struct.unpack_from("<IHHHHII", frame)
    if magic != MAGIC or version != VERSION:
        raise Malformed("magic or version")
    if length > MAX_PAYLOAD or len(frame) < HEADER + length:
        raise Malformed("length")
    return op, flags, rid, frame[HEADER:HEADER + length]


def reply(op, flags, rid, status, body=b""):
    head = struct.pack("<IHHHHII", MAGIC, VERSION, op, flags, 0, rid, 4 + len(body))
    return head + struct.pack("<i", status) + body


def path(rest):
    """(path, what follows it) of the u8 length and path bytes of a payload, or
    None when it is short, empty or not UTF-8. The one length byte is the
    bound of a path: 255 bytes, under the 256 the service would take."""
    if not rest or rest[0] == 0 or len(rest) < 1 + rest[0]:
        return None
    try:
        return rest[1:1 + rest[0]].decode(), rest[1 + rest[0]:]
    except UnicodeDecodeError:
        return None


def normal(name):
    """An absolute path with its "." and empty parts gone, or None for one
    that is not absolute or holds a ".." (the service refuses to climb)."""
    parts = [p for p in name.split("/") if p not in ("", ".")]
    if not name.startswith("/") or "\0" in name or ".." in parts:
        return None
    return "/" + "/".join(parts)
