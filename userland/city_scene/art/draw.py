#!/usr/bin/env python3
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
"""The towers of the City street, drawn here in code for NØNOS: stepped slabs
of dark steel with a lit grid of window panes, ledges, a mast and beacon
on the crown and, on some, a hanging sign. Every pane has an unlit twin
so city_scene can darken the windows of a tower. Written to baked/tower-N.npx
at the sizes the street lays out.

Run from this directory: python3 -I draw.py
"""

import importlib.util
import os

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("npx_draw", os.path.join(HERE, "../../nonos_scene/art/npx_draw.py"))
npx = importlib.util.module_from_spec(spec)
spec.loader.exec_module(npx)

# (width, height) of each tower, as the street lays them out.
SIZES = [(174, 448), (174, 316), (318, 448), (94, 428), (318, 444), (94, 332), (160, 448)]
WALL, LIT_EDGE, DEEP = (22, 28, 38), (40, 50, 64), (13, 17, 24)
TRIM, LEDGE, ROOF, MAST = (58, 72, 92), (88, 108, 132), (30, 38, 50), (84, 100, 120)
BEACON = (255, 72, 64)
SIGN = [(70, 230, 255), (255, 96, 208), (255, 196, 72)]
SIGN_BOX = (16, 20, 28)
GLASS = [(176, 228, 255), (128, 196, 244), (214, 242, 255), (96, 168, 226)]
UNLIT = {GLASS[0]: (18, 32, 44), GLASS[1]: (14, 26, 38), GLASS[2]: (22, 38, 50), GLASS[3]: (12, 22, 32)}
CELL = (12, 14)


def dark(c):
    return UNLIT.get(c, c)


def tiers(w, h, r):
    """The steps of the tower, bottom first: (x0, x1, top)."""
    out, x0, x1, top = [], 0, w, h
    floor = 40 + r(30)
    while True:
        step = 70 + r(110)
        top = max(floor, top - step)
        out.append((x0, x1, top))
        inset = 6 + r(3) * 4
        if top == floor or x1 - x0 - 2 * inset < 34:
            return out
        x0, x1 = x0 + inset, x1 - inset


def body(p, x0, x1, y0, y1, r, strip):
    """One step of the tower: wall, a grid of paired panes with sills and
    pilasters, a ledge every few floors, and an always-lit strip up its
    corners when `strip` names a colour."""
    p.rect(x0, y0, x1, y1, WALL)
    cols = (x1 - x0 - 8) // CELL[0]
    left = x0 + (x1 - x0 - cols * CELL[0]) // 2
    band = r(len(GLASS))
    ledge_every = 4 + r(3)
    for row, cy in enumerate(range(y0 + 8, y1 - CELL[1], CELL[1])):
        if row % ledge_every == ledge_every - 1:
            p.rect(x0, cy + 5, x1, cy + 8, LEDGE)
            p.rect(x0, cy + 8, x1, cy + 9, DEEP)
            continue
        g = GLASS[(band + row // ledge_every) % len(GLASS)]
        for c in range(cols):
            cx = left + c * CELL[0]
            for px0 in (cx + 1, cx + 6):
                p.rect(px0, cy + 3, px0 + 4, cy + 10, g)
                p.rect(px0, cy + 3, px0 + 4, cy + 4, GLASS[2] if g != GLASS[2] else GLASS[0])
            p.rect(cx + 1, cy + 11, cx + 10, cy + 12, TRIM)
            p.rect(cx + 11, cy, cx + 12, cy + CELL[1], LIT_EDGE)
            if r(23) == 0:
                p.rect(cx + 2, cy + 12, cx + 8, cy + 14, MAST)
                p.rect(cx + 3, cy + 12, cx + 4, cy + 13, DEEP)
    p.rect(x0, y0, x0 + 2, y1, LIT_EDGE)
    p.rect(x1 - 3, y0, x1, y1, DEEP)
    p.rect(x0, y0, x1, y0 + 2, TRIM)
    if strip:
        p.rect(x0, y0, x0 + 1, y1, strip)
        p.rect(x1 - 1, y0, x1, y1, strip)
        p.rect(x0, y0, x1, y0 + 1, strip)


def crown(p, x0, x1, top, r):
    """The roof: plant and a water tank, a mast with rungs and a beacon,
    and aviation lights on the corners."""
    mid = (x0 + x1) // 2
    p.rect(x0 + 4, top - 6, x1 - 4, top, ROOF)
    p.rect(x0 + 6, top - 12, x0 + 20, top - 6, TRIM)
    p.rect(x0 + 8, top - 10, x0 + 18, top - 9, DEEP)
    if x1 - x0 > 60:
        tx = x1 - 26
        p.rect(tx, top - 18, tx + 14, top - 6, MAST)
        p.rect(tx + 1, top - 17, tx + 13, top - 15, LEDGE)
        p.rect(tx + 2, top - 6, tx + 3, top, MAST)
        p.rect(tx + 11, top - 6, tx + 12, top, MAST)
    p.set(x0, top - 1, BEACON)
    p.set(x1 - 1, top - 1, BEACON)
    mast_top = max(2, top - 40 - r(40))
    p.rect(mid - 1, mast_top, mid + 1, top - 6, MAST)
    for y in range(mast_top + 6, top - 6, 8):
        p.rect(mid - 3, y, mid + 3, y + 1, MAST)
    p.rect(mid - 2, mast_top - 3, mid + 2, mast_top + 1, BEACON)


def sign(p, x, y, n, r):
    """A hanging sign of `n` lit marks, on the face of the tower."""
    colour = SIGN[r(len(SIGN))]
    p.rect(x, y, x + 12, y + 8 + n * 12, SIGN_BOX)
    p.rect(x, y, x + 12, y + 1, colour)
    p.rect(x, y + 7 + n * 12, x + 12, y + 8 + n * 12, colour)
    for i in range(n):
        top = y + 5 + i * 12
        shape = r(4)
        for (a, b, c, d) in [(3, 0, 9, 2), (3, 0, 5, 8), (7, 0, 9, 8), (3, 3, 9, 5)][: 2 + shape % 3]:
            p.rect(x + a, top + b, x + c, top + d, colour)


def tower(w, h, seed):
    r = npx.rng(seed + 7)
    p = npx.Pic(w, h)
    steps = tiers(w, h, r)
    bottom = h
    strip = SIGN[seed % len(SIGN)] if seed % 3 == 1 else None
    for (x0, x1, top) in steps:
        body(p, x0, x1, top, bottom, r, strip)
        bottom = top + 2
    x0, x1, top = steps[-1]
    crown(p, x0, x1, top, r)
    if w > 120 and seed % 2 == 0:
        sx = steps[0][0] + 4 if seed % 4 == 0 else steps[0][1] - 16
        sign(p, sx, steps[0][2] + 30, 4 + r(4), r)
    return p


def main():
    out = os.path.join(HERE, "baked")
    for i, (w, h) in enumerate(SIZES):
        npx.write(os.path.join(out, f"tower-{i}.npx"), tower(w, h, i), dark=dark)


if __name__ == "__main__":
    main()
