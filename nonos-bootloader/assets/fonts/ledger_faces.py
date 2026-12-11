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
"""The faces of the verification ledger (src/display/boot/ledger): four
roles, each rasterised at its own size for every optical step, so a label is
drawn from a face cut for its size, never a scaled one. Geist faces carry
their kerning, measured by shaping each pair with HarfBuzz at the weight.

Roles at 1080 lines: label Geist 500 15 px, value JetBrains Mono 15 px,
telemetry JetBrains Mono 12 px, verified Geist 500 28 px, and its time in
JetBrains Mono 28 px. A step multiplies
them; the loader takes the step nearest its display height over 1080."""

import io

import uharfbuzz as hb
from fontTools.ttLib import TTFont

STEPS = [0.71, 0.83, 1.0, 1.17, 1.33, 1.6, 2.0]
CAPS = " ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789·.-/+:"
MONO = None  # the characters the loader draws: charset.py
VERIFIED = " VERIFIED"
TIME = " ·0123456789.s"
ROLES = [("geist", 500, 15, CAPS), ("mono", 0, 15, MONO), ("mono", 0, 12, MONO),
         ("geist", 500, 28, VERIFIED), ("mono", 0, 28, TIME)]


def byte_of(ch):
    from make_atlas import EXTRA
    for code, c in EXTRA.items():
        if c == ch:
            return code
    return ord(ch)


def kerning(path, wght, chars, px):
    """(left, right, adjust in 1/64 px) for every pair of `chars` that kerns."""
    f = TTFont(path)
    f.flavor = None
    buf = io.BytesIO()
    f.save(buf)
    font = hb.Font(hb.Face(hb.Blob(buf.getvalue())))
    font.set_variations({"wght": wght})
    upem = font.face.upem

    def advances(s):
        b = hb.Buffer()
        b.add_str(s)
        b.guess_segment_properties()
        hb.shape(font, b, {"kern": True})
        return [p.x_advance for p in b.glyph_positions]

    alone = {c: advances(c)[0] for c in chars}
    pairs = []
    for a in chars:
        for b in chars:
            k = advances(a + b)[0] - alone[a]
            if k:
                pairs.append((byte_of(a), byte_of(b), round(k / upem * px * 64)))
    return [p for p in pairs if p[2]]


def ledger_faces(geist, mono):
    from make_atlas import render
    faces = []
    for step in STEPS:
        for font, wght, base, chars in ROLES:
            px = max(8, round(base * step))
            path = geist if font == "geist" else mono
            if chars is None:
                from make_atlas import CODES
                from charset import drawn
                used = drawn() | {byte_of(c) for c in "Ø·…≥×"}
                chars = "".join(ch for code, ch in CODES if code in used)
            codes = [(byte_of(c), c) for c in chars]
            ascent, line, glyphs = render(path, wght, px, mono, codes)
            kern = kerning(path, wght, chars, px) if font == "geist" else []
            faces.append((px, wght // 100, ascent, line, glyphs, kern))
    return faces
