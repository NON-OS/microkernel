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

"""A PNG as frame.py reads it: (width, height, rgb bytes).

The screendump of QEMU writes PNG as 8-bit RGB or RGBA, non-interlaced
(ui/console.c via libpng), and that is what this decodes, with the standard
library alone: the chunks, zlib, and the five scanline filters. Anything else
(palette, grey, 16-bit, interlaced) is refused, never guessed at."""

import struct
import zlib

SIGNATURE = b"\x89PNG\r\n\x1a\n"
CHANNELS = {2: 3, 6: 4}  # colour type: RGB, RGBA


def _chunks(data):
    i = len(SIGNATURE)
    while i + 8 <= len(data):
        n, kind = struct.unpack(">I4s", data[i:i + 8])
        body = data[i + 8:i + 8 + n]
        if len(body) != n:
            raise ValueError("PNG chunk shorter than its length")
        yield kind, body
        i += 12 + n


def _paeth(a, b, c):
    p = a + b - c
    pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
    if pa <= pb and pa <= pc:
        return a
    return b if pb <= pc else c


def _unfilter(raw, w, h, bpp):
    stride = w * bpp
    out, prev = bytearray(), bytearray(stride)
    for y in range(h):
        at = y * (stride + 1)
        kind, line = raw[at], bytearray(raw[at + 1:at + 1 + stride])
        if len(line) != stride:
            raise ValueError("PNG image data shorter than its header says")
        if kind == 1:
            for x in range(bpp, stride):
                line[x] = (line[x] + line[x - bpp]) & 255
        elif kind == 2:
            for x in range(stride):
                line[x] = (line[x] + prev[x]) & 255
        elif kind == 3:
            for x in range(stride):
                left = line[x - bpp] if x >= bpp else 0
                line[x] = (line[x] + ((left + prev[x]) >> 1)) & 255
        elif kind == 4:
            for x in range(stride):
                left = line[x - bpp] if x >= bpp else 0
                up_left = prev[x - bpp] if x >= bpp else 0
                line[x] = (line[x] + _paeth(left, prev[x], up_left)) & 255
        elif kind != 0:
            raise ValueError("PNG scanline filter %d unknown" % kind)
        out += line
        prev = line
    return bytes(out)


def read_png(data):
    """(width, height, rgb bytes) of an 8-bit RGB or RGBA PNG. Raises
    ValueError on any other PNG, a damaged one, or a file that is not one."""
    if not data.startswith(SIGNATURE):
        raise ValueError("not a PNG")
    head, idat = None, bytearray()
    for kind, body in _chunks(data):
        if kind == b"IHDR":
            head = struct.unpack(">IIBBBBB", body)
        elif kind == b"IDAT":
            idat += body
        elif kind == b"IEND":
            break
    if head is None:
        raise ValueError("PNG without IHDR")
    w, h, depth, colour, _, _, interlace = head
    if depth != 8 or colour not in CHANNELS or interlace:
        raise ValueError("PNG not 8-bit RGB or RGBA, non-interlaced")
    try:
        raw = zlib.decompress(bytes(idat))
    except zlib.error as e:
        raise ValueError("PNG image data damaged: %s" % e)
    bpp = CHANNELS[colour]
    px = _unfilter(raw, w, h, bpp)
    if bpp == 4:
        px = b"".join(px[i:i + 3] for i in range(0, len(px), 4))
    return w, h, px
