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


def size(ppm):
    """(width, height) of a binary PPM screendump."""
    parts = ppm.split(b"\n", 3)
    dims = parts[1].split() if len(parts) == 4 and parts[0] == b"P6" else []
    if len(dims) != 2 or not all(d.isdigit() and int(d) > 0 for d in dims):
        raise ValueError("a screendump is a binary PPM with a size")
    return int(dims[0]), int(dims[1])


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


def click(sock, x, y, width, height):
    """A left click at pixel (x, y) of a `width` by `height` screen, through
    the guest's USB tablet, whose axes run 0 to 32767 across the screen."""
    at = [{"type": "abs", "data": {"axis": "x", "value": x * 32767 // max(width - 1, 1)}},
          {"type": "abs", "data": {"axis": "y", "value": y * 32767 // max(height - 1, 1)}}]
    qmp(sock, "input-send-event", events=at)
    for down in (True, False):
        qmp(sock, "input-send-event", events=[{"type": "btn", "data": {"button": "left", "down": down}}])


def find(ppm, rgb, box, near=40):
    """(count, centre) of the pixels of `box` within `near` of colour `rgb`
    on every channel; centre None when there are none."""
    parts = ppm.split(b"\n", 3)
    w, px, (x0, y0, bw, bh) = int(parts[1].split()[0]), parts[3], box
    want, xs, ys = bytes.fromhex(rgb), 0, []
    for y in range(y0, y0 + bh):
        row = px[3 * (w * y + x0):3 * (w * y + x0 + bw)]
        hits = [i // 3 for i in range(0, len(row) - 2, 3)
                if all(abs(row[i + c] - want[c]) <= near for c in range(3))]
        xs += sum(hits)
        ys += [y] * len(hits)
    n = len(ys)
    return n, ((x0 + xs // n, sum(ys) // n) if n else None)


def differs(a, b, box, still=200):
    """Whether more than `still` pixels of `box` differ between screendumps
    `a` and `b`. A blinking text caret, about 40 pixels, is no change: GTK
    blinks it for 10 s after the last key, and a page that waited for it to
    stop would be timed by the caret, not by its drawing."""
    pa, pb = a.split(b"\n", 3), b.split(b"\n", 3)
    w, x, y, bw, bh = int(pa[1].split()[0]), *box
    n = 0
    for r in range(y, y + bh):
        ra, rb = pa[3][3 * (w * r + x):3 * (w * r + x + bw)], pb[3][3 * (w * r + x):3 * (w * r + x + bw)]
        if ra != rb:
            n += sum(ra[i:i + 3] != rb[i:i + 3] for i in range(0, len(ra), 3))
            if n > still:
                return True
    return False
