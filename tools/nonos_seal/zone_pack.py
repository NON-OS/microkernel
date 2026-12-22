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

"""The compiled zones of the pinned time zone data in one file, which the
C library reads a zone from (userland/nonos_musl/overlay/src/nonos/zone_pack.c):
the store holds at most 512 entries and the data has about 600 zones. The
layout is that of the tzdata file of Android."""

import os
import re
import struct
import sys

from .zone_files import zones

HEAD, ROW = 24, 52
# One letter: "tzdata" and the release fill 11 of the 12 bytes, and the
# C library refuses a version with no NUL after it.
VERSION = re.compile(r"# version (\d{4}[a-z])")


def version(root):
    """The release of the data, from the first line of tzdata.zi."""
    with open(os.path.join(root, "tzdata.zi"), encoding="ascii") as source:
        match = VERSION.fullmatch(source.readline().rstrip("\n"))
    if not match:
        sys.exit("  tzdata.zi names no release of the time zone data")
    return match.group(1)


def pack(found, release):
    """The bytes of the pack: names sorted, each body stored once."""
    names = sorted(found)
    index = HEAD
    data = index + ROW * len(names)
    bodies, rows = bytearray(), bytearray()
    starts = {}
    for name in names:
        body = found[name]
        if body not in starts:
            starts[body] = len(bodies)
            bodies += body
        rows += struct.pack(">40sIII", name.encode("ascii"), starts[body], len(body), 0)
    head = struct.pack(">12sIII", f"tzdata{release}".encode("ascii"), index, data, data + len(bodies))
    return head + bytes(rows) + bytes(bodies)


def write(root, out):
    """Write the pack of the data under root to out; return out."""
    os.makedirs(os.path.dirname(out), exist_ok=True)
    with open(out, "wb") as dest:
        dest.write(pack(zones(root), version(root)))
    return out
