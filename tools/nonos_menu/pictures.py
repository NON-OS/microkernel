# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The pictures of the menu: PNG files of 256 colours in art/. A terminal that
shows pictures is sent the file; for the others the picture is read here and
drawn with the four quarters of each cell. A picture that is not there leaves
the page flat."""

import json
import os
import struct
import zlib

HERE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "art")
EVEN = 300                      # two colours this near are drawn as one
TITLE = 60                      # the size the letters were drawn in
LETTERS = []                    # read once: (width, height, rows, where each letter is)
QUARTERS = " ▘▝▀▖▌▞▛▗▚▐▜▄▙▟█"        # by the bits of the quarters drawn: 1 and 2 above, 4 and 8 below


def chunks(data):
    """[(name, body)] of a PNG."""
    at, out = 8, []
    while at < len(data):
        size, name = struct.unpack(">I4s", data[at:at + 8])
        out.append((name, data[at + 8:at + 8 + size]))
        at += 12 + size
    return out


def pack(parts):
    out = b"\x89PNG\r\n\x1a\n"
    for name, body in parts:
        out += struct.pack(">I", len(body)) + name + body + struct.pack(">I", zlib.crc32(name + body))
    return out


def solid(rgb, alpha):
    """A picture of one dot, for a tone laid over another picture."""
    return pack([(b"IHDR", struct.pack(">IIBBBBB", 1, 1, 8, 6, 0, 0, 0)),
                 (b"IDAT", zlib.compress(bytes((0, *rgb, round(alpha * 255))))), (b"IEND", b"")])


def title(text, size, rgb):
    """The picture of a title, put together from the letters of art/letters.png
    and three rows high; "" of it where a letter is not there."""
    w, h, lines, about = letters()
    if any(ch not in about["wide"] for ch in text):
        return b""
    pad, x, spots = about["pad"], 0, []
    for i, ch in enumerate(text):
        x += about["kern"].get(text[i - 1:i + 1], 0) if i else 0
        if ch != " ":
            spots.append((x, about["at"][ch], about["wide"][ch] + 2 * pad))
        x += about["wide"][ch]
    wide, high = x + 2 * pad, h * TITLE // size
    out = bytearray()
    for y in range(high):
        row = bytearray(wide)
        for to, at, n in spots if y < h else ():
            some = lines[y][at:at + n]
            row[to:to + n] = bytes(map(max, row[to:to + n], some)) if any(row[to:to + n]) else some
        out += b"\0" + row[pad:]           # its first letter stands on the column
    return pack([(b"IHDR", struct.pack(">IIBBBBB", wide - pad, high, 8, 3, 0, 0, 0)), (b"PLTE", bytes(rgb) * 256),
                 (b"tRNS", bytes(range(256))), (b"IDAT", zlib.compress(bytes(out))), (b"IEND", b"")])


def title_cells(text, size, cell):
    """How many columns the picture of a title takes, or 0 where there is none."""
    _, h, _, about = letters()
    if any(ch not in about["wide"] for ch in text):
        return 0
    wide = sum(about["wide"][c] for c in text) + sum(about["kern"].get(text[i:i + 2], 0) for i in range(len(text) - 1)) + about["pad"]
    return -(-wide * 3 * cell[1] * size // (h * TITLE * cell[0]))


def letters():
    if not LETTERS:
        with open(os.path.join(HERE, "letters.json"), encoding="utf-8") as f:
            LETTERS.append((*plain(read("letters")), json.load(f)))
    return LETTERS[0]


def size(data):
    return struct.unpack(">II", data[16:24])


def path(name):
    return os.path.join(HERE, name + ".png")


def there(name):
    return bool(name) and os.path.exists(path(name))


def read(name):
    with open(path(name), "rb") as f:
        return f.read()


def plain(data):
    """(width, height, [row of palette numbers]) of a PNG as make_art.py writes them."""
    parts = dict(chunks(data))
    w, h, depth, kind = struct.unpack(">IIBB", parts[b"IHDR"][:10])
    raw = zlib.decompress(parts[b"IDAT"])
    rows = [raw[y * (w + 1):(y + 1) * (w + 1)] for y in range(h)]
    if (depth, kind) != (8, 3) or any(row[:1] != b"\0" for row in rows):
        raise ValueError("not a picture make_art.py wrote")
    return w, h, [row[1:] for row in rows]


def dots(data):
    """(width, height, [row of (r, g, b)]) of the same."""
    w, h, rows = plain(data)
    of = dict(chunks(data))[b"PLTE"]
    colour = [tuple(of[i:i + 3]) for i in range(0, len(of), 3)]
    return w, h, [[colour[i] for i in row] for row in rows]


def shown(w, h, wide, high):
    """The part of a w by h picture that fills wide by high dots: its middle,
    x, y, width and height."""
    if w * high > h * wide:
        cut = h * wide // high
        return (w - cut) // 2, 0, cut, h
    cut = w * high // wide
    return 0, (h - cut) // 2, w, cut


def shrink(picture, columns, rows, cell=(1, 2)):
    """`picture` as rows of columns * 2 by rows * 2 quarters, each the mean of its dots."""
    w, h, lines = picture
    x0, y0, cw, ch = shown(w, h, columns * cell[0], rows * cell[1])
    out = []
    for y in range(rows * 2):
        ya = y0 + y * ch // (rows * 2)
        yb = max(ya + 1, y0 + (y + 1) * ch // (rows * 2))
        some, line = lines[ya:yb], []
        for x in range(columns * 2):
            xa = x0 + x * cw // (columns * 2)
            xb = max(xa + 1, x0 + (x + 1) * cw // (columns * 2))
            got = [dot for row in some for dot in row[xa:xb]]
            line.append(tuple(sum(d[i] for d in got) // len(got) for i in range(3)))
        out.append(line)
    return out


def split(four):
    """(glyph, colour of its drawn quarters, colour of the rest) nearest to four quarters."""
    best = None
    for mask in range(8):
        sides = [[q for i, q in enumerate(four) if (mask >> i & 1) == side] for side in (1, 0)]
        mean = [tuple(sum(c) // len(some) for c in zip(*some)) if some else None for some in sides]
        off = sum((a - b) ** 2 for some, m in zip(sides, mean) for q in some for a, b in zip(q, m))
        if best is None or off < best[0]:
            best = (off, QUARTERS[mask], mean[0] or mean[1], mean[1])
    return best[1:]


_CELLS = {}


def cells(name, columns, rows):
    """[[(glyph, colour, background, mean)]] of a picture over a whole screen;
    kept, since a page is drawn anew at every key."""
    key = (name, columns, rows)
    if key not in _CELLS:
        if len(_CELLS) > 6:
            _CELLS.clear()
        q = shrink(dots(read(name + "-cells")), columns, rows)
        out = []
        for y in range(rows):
            line = []
            for x in range(columns):
                four = (q[2 * y][2 * x], q[2 * y][2 * x + 1], q[2 * y + 1][2 * x], q[2 * y + 1][2 * x + 1])
                mean = tuple(sum(c) // 4 for c in zip(*four))
                glyph, a, b = split(four)
                if sum((i - j) ** 2 for i, j in zip(a, b)) < EVEN:
                    glyph, a, b = " ", mean, mean       # so that text copied from the page is text
                line.append((glyph, a, b, mean))
            out.append(line)
        _CELLS[key] = out
    return _CELLS[key]
