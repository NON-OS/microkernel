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
"""The skyline of the terminal street, drawn here in code for NØNOS with the
City street tower drawer (city_scene/art/draw.py), and its window map.

- towers: a row of towers along the street, each pane with an unlit twin;
- towers-rooms: which window each pane belongs to, numbered west to east.
  A window is a band of floors of one tower, so the 36 windows of the street
  (six groups of six, windows.rs) cover every pane: a pane in no window
  would always be lit.

Run from this directory: python3 -I draw_towers.py
"""

import importlib.util
import os

HERE = os.path.dirname(os.path.abspath(__file__))


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, path))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


npx = load("npx_draw", "../npx_draw.py")
towers = load("tower_draw", "../../../city_scene/art/draw.py")

W, H, WINDOWS = 1040, 200, 36
# (width, height) of each tower west to east, and the gap after it.
ROW = [(94, 150, 4), (150, 196, 2), (80, 120, 6), (128, 176, 3), (110, 140, 2),
       (160, 200, 5), (86, 128, 3), (136, 184, 0)]


def skyline():
    """The towers, and per tower its left edge, top and size."""
    p, placed, x = npx.Pic(W, H), [], 0
    for i, (w, h, gap) in enumerate(ROW):
        p.put(towers.tower(w, h, 20 + i), x, H - h)
        placed.append((x, H - h, w, h))
        x += w + gap
    return p, placed


def rooms(p, placed):
    """The panes of each tower cut into bands of floors, the bands shared out by
    tower area so there are WINDOWS in all, numbered west to east, top down."""
    area = sum(w * h for (_, _, w, h) in placed)
    shares = [max(2, round(WINDOWS * w * h / area)) for (_, _, w, h) in placed]
    while sum(shares) > WINDOWS:
        shares[shares.index(max(shares))] -= 1
    while sum(shares) < WINDOWS:
        shares[shares.index(min(shares))] += 1
    grid, n = [0] * (W * H), 0
    for (x0, top, w, h), k in zip(placed, shares):
        band = -(-h // k)
        for b in range(k):
            n += 1
            for y in range(top + b * band, min(H, top + (b + 1) * band)):
                for x in range(x0, x0 + w):
                    if p.px[y][x] in towers.UNLIT:
                        grid[y * W + x] = n
    return grid, n


def main():
    p, placed = skyline()
    out = os.path.join(HERE, "baked")
    npx.write(os.path.join(out, "towers.npx"), p, dark=towers.dark)
    grid, n = rooms(p, placed)
    with open(os.path.join(out, "towers-rooms.npx"), "wb") as f:
        f.write(npx.encode_plain(grid, W, H))
    print(f"drawn: {n} windows")


if __name__ == "__main__":
    main()
