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
"""The panel of the guest as text and as a PNG.

Rows of text sit at any height, since the stage, the kernel console and the
stop screen step by different amounts, but every glyph starts on a multiple
of 16 pixels. A cell no glyph matches is written as UNREADABLE, never
guessed, and a row is taken for text only when most of its cells are read.
"""

import struct
import zlib

UNREADABLE = "\ufffd"
SCALE = 2
CELL_W, CELL_H = 8 * SCALE, 16 * SCALE
# A channel at half its range or more is ink: the ground of the stop screen
# is darker, every text colour brighter.
INK = 0x200


def _lit(value):
    return max(value >> 20 & 0x3FF, value >> 10 & 0x3FF, value & 0x3FF) >= INK


def _rows(raw, width, height, stride):
    """For each pixel row, one byte a cell: its eight font pixels."""
    out = []
    for y in range(height):
        line = raw[y * stride:y * stride + width * 4]
        if not any(line):
            out.append(None)
            continue
        ink = [_lit(v) for v in struct.unpack(f"<{width}I", line)[::SCALE]]
        out.append(bytes(sum(on << 7 - i for i, on in enumerate(ink[x:x + 8]))
                         for x in range(0, len(ink) - 7, 8)))
    return out


def _line(rows, top, cells, glyphs):
    """The text whose glyphs start at `top`, or None."""
    picked = [rows[top + SCALE * k] or bytes(cells) for k in range(16)]
    chars = [glyphs.get(bytes(cell), UNREADABLE) for cell in zip(*picked)]
    inked = [c for c in chars if c != " "]
    if not inked or inked.count(UNREADABLE) * 4 > len(inked):
        return None
    return "".join(chars).rstrip()


def text(raw, width, height, stride, glyphs):
    """The lines of text on a panel of x2r10g10b10 pixels, top to bottom."""
    rows, lines, top = _rows(raw, width, height, stride), [], 0
    while top + CELL_H <= height:
        line = _line(rows, top, width // CELL_W, glyphs)
        if line is None:
            top += 1
        else:
            lines.append(line)
            top += CELL_H
    return lines


def _chunk(kind, data):
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))


def png(raw, width, height, stride):
    """The panel as a PNG, at full size."""
    body = bytearray()
    for y in range(height):
        body.append(0)
        for v in struct.unpack_from(f"<{width}I", raw, y * stride):
            body += bytes((v >> 22 & 0xFF, v >> 12 & 0xFF, v >> 2 & 0xFF))
    head = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    return (b"\x89PNG\r\n\x1a\n" + _chunk(b"IHDR", head) + _chunk(b"IDAT", zlib.compress(bytes(body), 6))
            + _chunk(b"IEND", b""))
