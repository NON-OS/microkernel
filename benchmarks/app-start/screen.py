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
"""What the CMP-APP harness sees of a guest: QMP commands on its socket,
and its screendumps turned into PNG with the standard library alone, so
the pictures need no package beyond Python."""

import json
import socket
import struct
import zlib


def png(ppm):
    """A PNG of a binary PPM screendump, written with zlib alone. Anything
    but an 8-bit P6 with every pixel present raises ValueError, so a cut
    dump is never saved as a picture."""
    parts = ppm.split(b"\n", 3)
    if len(parts) != 4 or parts[0] != b"P6" or parts[2] != b"255":
        raise ValueError("a screendump is an 8-bit binary PPM")
    dims, px = parts[1].split(), parts[3]
    if len(dims) != 2 or not all(d.isdigit() for d in dims):
        raise ValueError(f"a PPM size is two numbers, not {parts[1][:40]!r}")
    w, h = map(int, dims)
    if not (0 < w <= 1 << 14 and 0 < h <= 1 << 14) or len(px) < w * h * 3:
        raise ValueError(f"a {w}x{h} PPM with {len(px)} bytes of pixels")
    raw = b"".join(b"\x00" + px[y * w * 3:(y + 1) * w * 3] for y in range(h))

    def chunk(kind, body):
        return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body) & 0xFFFFFFFF)

    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(raw, 6)) + chunk(b"IEND", b""))


def qmp(sock, command, **args):
    """The reply line of one QMP `command` on the socket `sock`."""
    s = socket.socket(socket.AF_UNIX)
    s.connect(sock)
    f = s.makefile("rw")
    f.readline()
    for c in ({"execute": "qmp_capabilities"}, {"execute": command, "arguments": args}):
        f.write(json.dumps(c) + "\n")
        f.flush()
        reply = f.readline()
    s.close()
    return reply
