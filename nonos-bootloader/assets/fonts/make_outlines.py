# NØNOS Operating System
# Copyright (C) 2026 NØNOS Contributors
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
"""Take the outlines the art screens set their type from into screens.nxo,
which src/display/tui/face.rs embeds: Geist at four weights and JetBrains
Mono, cut to the characters a screen can name, and the official logo of
paper/logo as a last face, one glyph a path and one for its mark. An outline is filled at the size
the display asks for, so no size is scaled from another.

"NXO1", a face count, three zero bytes. Per face (16 B): u16 units per em,
i16 ascent, i16 descent, u16 glyph count, u32 glyph table offset, u32 kerning
offset. Per glyph (8 B): code, contour count, u16 advance, u32 data offset. A
contour is a u8 point count and its points, i16 x and y, x doubled with the
low bit set on the curve; two points in a row off the curve have one on it
between them. Kerning: u16 pair count, then per pair left, right, i16
adjustment, sorted. All little-endian. Needs fonttools, brotli and
uharfbuzz."""

import argparse
import io
import os
import re
import struct
import sys

import uharfbuzz as hb
from fontTools.pens.cu2quPen import Cu2QuPen
from fontTools.pens.recordingPen import DecomposingRecordingPen, RecordingPen
from fontTools.svgLib.path import parse_path
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "screens.nxo")
LOGO = os.path.join(HERE, "../../../paper/logo/nonos-logo-white.svg")
LOGO_H, LOGO_W, LOGO_UNIT = 500, 1428, 10
# The byte codes of what Latin-1 lacks, among them the angle marks of a value
# that steps. The lines on COM1 map them back (display/tui/text.rs).
EXTRA = {0xD8: "Ø", 0xF8: "ø", 0xB7: "·", 0xD7: "×", 0x18: "↑", 0x19: "↓", 0x10: "→", 0x11: "←",
         0x85: "…", 0xB3: "≥", 0x8B: "‹", 0x9B: "›", 0x02: "×"}
CODES = [(c, chr(c)) for c in range(0x20, 0x7F)] + sorted(EXTRA.items())
# Text, options and entries, labels and titles, the selection; then the mono.
WEIGHTS = [410, 480, 560, 605]
# The alternates of the kit: the plain figures of one width.
FEATURES = {"liga": False, "ss01": True, "tnum": True}


def plain(font):
    font.flavor = None
    buf = io.BytesIO()
    font.save(buf)
    return hb.Font(hb.Face(hb.Blob(buf.getvalue())))


def shape(font, s, features):
    b = hb.Buffer()
    b.add_str(s)
    b.guess_segment_properties()
    hb.shape(font, b, features)
    return b


def points(glyphs, name):
    pen = DecomposingRecordingPen(glyphs)
    glyphs[name].draw(pen)
    return contours_of(pen.value, name)


def contours_of(ops, name):
    """The contours of an outline as TrueType points (x, y, on the curve)."""
    out, cur = [], []
    for op, args in ops:
        if op == "moveTo":
            cur = [(*args[0], True)]
        elif op == "lineTo":
            cur.append((*args[0], True))
        elif op == "qCurveTo":
            cur += [(*p, False) for p in args[:-1]]
            if args[-1] is not None:
                cur.append((*args[-1], True))
        elif op == "closePath":
            if len(cur) > 1 and cur[0] == cur[-1]:
                cur.pop()
            out.append(cur)
        else:
            sys.exit(f"make_outlines: {name} has a {op}")
    return out


def face(font, features, kerned, fallback=None):
    shaper, glyphs, order = plain(font), font.getGlyphSet(), font.getGlyphOrder()
    cmap, out, advance = font.getBestCmap(), [], {}
    for code, ch in CODES:
        if ord(ch) not in cmap:
            if fallback is None:
                sys.exit(f"make_outlines: no {ch!r}")
            scale = font["head"].unitsPerEm / fallback["head"].unitsPerEm
            other = fallback.getGlyphSet()
            name = fallback.getBestCmap()[ord(ch)]
            adv = round(other[name].width * scale)
            pts = [[(round(x * scale), round(y * scale), on) for x, y, on in c]
                   for c in points(other, name)]
        else:
            b = shape(shaper, ch, features)
            adv, pts = b.glyph_positions[0].x_advance, points(glyphs, order[b.glyph_infos[0].codepoint])
        advance[code] = adv
        out.append((code, adv, [[(round(x), round(y), on) for x, y, on in c] for c in pts]))
    pairs = []
    for ca, a in CODES if kerned else []:
        for cb, b in CODES:
            if ord(a) in cmap and ord(b) in cmap:
                k = shape(shaper, a + b, features).glyph_positions[0].x_advance - advance[ca]
                if k:
                    pairs.append((ca, cb, k))
    h = font["hhea"]
    return font["head"].unitsPerEm, h.ascent, h.descent, sorted(out), sorted(pairs)


def area(c):
    return sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(c, c[1:] + c[:1])) / 2


def wound(contours, first=True):
    """Contours nested one in the next, wound for the nonzero rule: by falling
    size, each turns against the one around it."""
    by_size = sorted(contours, key=lambda c: -abs(area(c)))
    return [c if (area(c) > 0) == ((i % 2 == 0) == first) else c[::-1]
            for i, c in enumerate(by_size)]


def logo():
    """The filled paths of the official logo, 0x41 up, and as 0xD8 its mark
    alone: the contour the tile is cut by, with the two counters cut back."""
    paths = []
    for i, tag in enumerate(re.findall(r"<path[^>]*>", open(LOGO, encoding="utf-8").read())):
        if ' fill="#FFFFFF"' not in tag:
            continue
        quads = RecordingPen()
        parse_path(re.search(r' d="([^"]*)"', tag).group(1), Cu2QuPen(quads, 0.05, all_quadratic=True))
        paths.append(([[(round(x * LOGO_UNIT), round((LOGO_H - y) * LOGO_UNIT), on) for x, y, on in c]
                       for c in contours_of(quads.value, f"logo path {i}")], "evenodd" in tag))
    *_, (left, _), (right, _), (tile, evenodd) = paths
    if not evenodd or len(tile) != 2 or len(left) != 1 or len(right) != 1:
        sys.exit("make_outlines: the logo is not the one this script knows")
    out = [(0x41 + i, LOGO_W * LOGO_UNIT, wound(c) if eo else c) for i, (c, eo) in enumerate(paths)]
    ring = min(tile, key=lambda c: abs(area(c)))
    mark = wound([ring]) + wound(left, False) + wound(right, False)
    out.append((0xD8, 450 * LOGO_UNIT, mark))
    return LOGO_H * LOGO_UNIT, LOGO_H * LOGO_UNIT, 0, out, []


def pack(faces):
    head = bytearray(b"NXO1" + bytes([len(faces), 0, 0, 0]))
    table_at = len(head) + 16 * len(faces)
    data_at = table_at + 8 * sum(len(f[3]) for f in faces)
    tables, data, kerns, kern_rows = bytearray(), bytearray(), bytearray(), []
    for f in faces:
        kern_rows.append(len(kerns) if f[4] else None)
        if f[4]:
            kerns += struct.pack("<H", len(f[4])) + b"".join(struct.pack("<BBh", *p) for p in f[4])
    for f, kern in zip(faces, kern_rows):
        table = table_at + len(tables)
        for code, adv, contours in f[3]:
            tables += struct.pack("<BBHI", code, len(contours), adv, data_at + len(data))
            for c in contours:
                data += bytes([len(c)])
                data += b"".join(struct.pack("<hh", x * 2 + on, y) for x, y, on in c)
        head += struct.pack("<HhhHI", f[0], f[1], f[2], len(f[3]), table)
        head += struct.pack("<I", 0 if kern is None else 1 + kern)
    kern_at = data_at + len(data)
    for i in range(len(faces)):
        at = 8 + 16 * i + 12
        k = struct.unpack_from("<I", head, at)[0]
        struct.pack_into("<I", head, at, kern_at + k - 1 if k else 0)
    return bytes(head + tables + data + kerns)


def build():
    mono = TTFont(os.path.join(HERE, "JetBrainsMono-Regular.ttf"))
    faces = []
    for w in WEIGHTS:
        geist = TTFont(os.path.join(HERE, "GeistVariable.woff2"))
        faces.append(face(instantiateVariableFont(geist, {"wght": w}), FEATURES, True, mono))
    faces.append(face(mono, {"calt": False, "liga": False}, False))
    faces.append(logo())
    return pack(faces)


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--check", action="store_true", help="fail when screens.nxo differs")
    a = ap.parse_args()
    out = build()
    print(f"screens.nxo {len(out)} bytes")
    if not a.check:
        open(OUT, "wb").write(out)
    elif not os.path.exists(OUT) or open(OUT, "rb").read() != out:
        sys.exit("make_outlines: screens.nxo is stale, run make_outlines.py")


if __name__ == "__main__":
    main()
