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
"""The street sky and far city, drawn here in code for NØNOS, and the
catwalk the street stands on. Every image tiles along the street:

- sky-1: the night, deep navy at the top to a cold glow at the horizon,
  in dithered bands, with stars;
- sky-2: the far skyline, slabs in the haze with a few lit windows;
- sky-3: the nearer skyline, taller towers, masts and lit signs;
- catwalk: one plate of the deck, its lit edge, tread and rail;
- strut: the truss under the deck, with a service light.

Run from this directory: python3 -I draw_sky.py
"""

import importlib.util
import os

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("npx_draw", os.path.join(HERE, "../npx_draw.py"))
npx = importlib.util.module_from_spec(spec)
spec.loader.exec_module(npx)

NIGHT = [(4, 6, 28), (8, 12, 44), (12, 22, 62), (18, 36, 82), (30, 58, 104), (52, 92, 132), (88, 136, 168)]
STAR, STAR_DIM = (220, 236, 255), (110, 130, 170)
BAYER = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]


def night(w, h):
    p = npx.Pic(w, h)
    r = npx.rng(11)
    for y in range(h):
        t = (y / (h - 1)) ** 1.8 * (len(NIGHT) - 1)
        lo, frac = int(t), t - int(t)
        for x in range(w):
            hi = min(lo + 1, len(NIGHT) - 1)
            p.px[y][x] = NIGHT[hi] if frac * 16 > BAYER[y % 4][x % 4] else NIGHT[lo]
    for _ in range(w // 6):
        x, y = r(w), r(h * 2 // 3)
        p.set(x, y, STAR if r(5) == 0 else STAR_DIM)
    return p


def skyline(w, h, seed, top, bodies, lights, masts):
    """Slabs along `w` that wrap at its edge, rising to `top` at most."""
    p = npx.Pic(w, h)
    r = npx.rng(seed)
    x = 0
    while x < w:
        bw = 14 + r(30)
        bh = top // 3 + r(top * 2 // 3)
        y0 = h - bh
        body = bodies[r(len(bodies))]
        for dx in range(bw):
            for y in range(y0, h):
                p.set((x + dx) % w, y, body)
        p.set(x % w, y0, bodies[-1])
        for wy in range(y0 + 4, h - 2, 5):
            for wx in range(2, bw - 2, 3):
                if r(9) == 0:
                    p.set((x + wx) % w, wy, lights[r(len(lights))])
        if masts and r(3) == 0:
            mx = (x + bw // 2) % w
            for y in range(y0 - 6 - r(10), y0):
                p.set(mx, y, bodies[-1])
            p.set(mx, y0 - 7, (255, 72, 64))
        x += bw + r(4)
    return p


def catwalk():
    p = npx.Pic(48, 42)
    p.rect(0, 0, 48, 42, (22, 26, 40))
    p.rect(0, 0, 48, 2, (176, 220, 255))
    p.rect(0, 2, 48, 4, (80, 104, 140))
    for x in range(0, 48, 6):
        p.rect(x, 4, x + 1, 14, (36, 44, 64))
    p.rect(0, 14, 48, 16, (60, 76, 104))
    p.rect(0, 16, 48, 30, (14, 18, 30))
    for x in range(2, 48, 12):
        p.rect(x, 18, x + 8, 20, (40, 52, 76))
        p.rect(x + 3, 21, x + 5, 28, (70, 230, 255))
    p.rect(0, 30, 48, 32, (60, 76, 104))
    p.rect(0, 32, 48, 42, (10, 12, 22))
    return p


def strut():
    p = npx.Pic(118, 56)
    steel, edge, lamp = (30, 38, 56), (70, 88, 116), (70, 230, 255)
    for x0 in (8, 104):
        p.rect(x0, 0, x0 + 6, 56, steel)
        p.rect(x0, 0, x0 + 1, 56, edge)
    for y0 in range(0, 48, 16):
        for i in range(96):
            p.rect(14 + i, y0 + i * 16 // 96, 15 + i, y0 + i * 16 // 96 + 2, steel)
            p.rect(14 + i, y0 + 16 - i * 16 // 96, 15 + i, y0 + 18 - i * 16 // 96, steel)
    p.rect(14, 0, 104, 3, edge)
    p.rect(56, 3, 62, 7, (20, 24, 36))
    p.rect(57, 7, 61, 9, lamp)
    return p


def main():
    out = os.path.join(HERE, "baked")
    npx.write(os.path.join(out, "sky-1.npx"), night(384, 224))
    far = skyline(384, 224, 3, 150, [(16, 28, 58), (20, 34, 66), (26, 44, 78)], [(70, 100, 140)], False)
    npx.write(os.path.join(out, "sky-2.npx"), far)
    near = skyline(1009, 224, 5, 200, [(10, 16, 34), (14, 20, 40), (18, 26, 48), (40, 56, 84)],
                   [(176, 228, 255), (120, 190, 240), (255, 96, 208), (70, 230, 255)], True)
    npx.write(os.path.join(out, "sky-3.npx"), near)
    npx.write(os.path.join(out, "catwalk.npx"), catwalk())
    npx.write(os.path.join(out, "strut.npx"), strut())


if __name__ == "__main__":
    main()
