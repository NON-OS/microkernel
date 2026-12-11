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

"""Bake the art of the city (src/, Warped City by Luis Zuno, public domain) into
the palette-indexed, run-length images nonos_scene reads (baked/*.npx).

Run from this directory with Pillow installed; commit baked/ with src/.

An .npx file: b"NPX1", width and height (u16 LE), frames (u8, laid side
by side), palette size n (u8), n RGB triples (index 0 is clear, the
palette starts at 1), a byte saying whether n dark indices follow (each
the unlit twin of colour, for the towers' windows), then (run, index) byte
pairs covering the image row by row.
"""

import json
import os
import struct
import sys

from PIL import Image

SRC = "src"
OUT = "baked"
# The towers' window glass: the greens of lit panes and of blinds.
GLASS = {(65, 128, 99), (209, 247, 186), (110, 196, 108), (70, 172, 120),
         (165, 236, 150), (37, 237, 207), (25, 78, 67)}
GROUPS = 6


def load(name):
    return Image.open(os.path.join(SRC, name)).convert("RGBA")


def write(name, img, frames=1, dark=None, plain=None):
    """Write img (RGBA) as name.npx; plain: a list of indices instead."""
    w, h = img.size if img is not None else plain[1]
    if plain is None:
        colours, idx = [], []
        px = img.load()
        for p in (px[x, y] for y in range(h) for x in range(w)):
            if p[3] < 128:
                idx.append(0)
                continue
            c = p[:3]
            if c not in colours:
                colours.append(c)
            idx.append(colours.index(c) + 1)
    else:
        colours, idx = [], plain[0]
    if len(colours) > 255 or max(idx) > 255:
        sys.exit(f"{name}: more than 255 colours or windows, more than an .npx holds")
    if dark is not None:
        for c in list(colours):
            if dark(c) not in colours:
                colours.append(dark(c))
    if len(colours) > 255:
        sys.exit(f"{name}: {len(colours)} colours with the unlit twins, more than an .npx holds")
    out = bytearray(b"NPX1") + struct.pack("<HHBB", w, h, frames, len(colours))
    for c in colours:
        out += bytes(c)
    if dark is not None:
        out.append(1)
        out += bytes(colours.index(dark(c)) + 1 for c in colours)
    else:
        out.append(0)
    k = 0
    while k < len(idx):
        run = 1
        while k + run < len(idx) and run < 255 and idx[k + run] == idx[k]:
            run += 1
        out += bytes((run, idx[k]))
        k += run
    with open(os.path.join(OUT, name + ".npx"), "wb") as f:
        f.write(out)
    return colours


def strip(frames):
    """Frames of one size, side by side."""
    w, h = frames[0].size
    s = Image.new("RGBA", (w * len(frames), h), (0, 0, 0, 0))
    for i, f in enumerate(frames):
        s.alpha_composite(f, (i * w, 0))
    return s


def breathe(img, waist):
    """The breath out of an idle figure: everything above `waist` one pixel
    lower, the legs as they stand."""
    out = img.copy()
    top = img.crop((0, 0, img.width, waist))
    out.paste((0, 0, 0, 0), (0, 0, img.width, waist))
    out.alpha_composite(top, (0, 1))
    return out


def unlit(c):
    """The colour of a pane with its light off: a deep teal at its brightness.
    Anything that is not glass stays as it is."""
    if c not in GLASS:
        return c
    l = (c[0] * 0.2 + c[1] * 0.7 + c[2] * 0.1) / 255
    return (int(8 + 20 * l), int(22 + 40 * l), int(28 + 40 * l))


def towers():
    m = json.load(open(os.path.join(SRC, "towers-map.json")))
    ts = load("towers-tiles.png")
    cols = ts.width // 16
    img = Image.new("RGBA", (m["width"] * 16, m["height"] * 16), (0, 0, 0, 0))
    lay = [l for l in m["layers"] if l["name"] == "Main Layer"][0]
    for i, g in enumerate(lay["data"]):
        g &= 0x1FFFFFFF
        if g:
            g -= 1
            tile = ts.crop(((g % cols) * 16, (g // cols) * 16, (g % cols) * 16 + 16, (g // cols) * 16 + 16))
            img.alpha_composite(tile, ((i % m["width"]) * 16, (i // m["width"]) * 16))
    img = img.crop((0, img.height - 200, 1040, img.height))
    return img


def rooms(img):
    """Each window, a connected patch of glass (panes and slats joined),
    numbered from 1 left to right; window n is in group (n - 1) % GROUPS,
    so the windows of each group are spread across the city."""
    w, h = img.size
    px = img.load()
    glass = [[px[x, y][3] > 128 and px[x, y][:3] in GLASS for x in range(w)] for y in range(h)]
    label = [[0] * w for _ in range(h)]
    found = []
    for y in range(h):
        for x in range(w):
            if glass[y][x] and not label[y][x]:
                stack, pts = [(x, y)], []
                label[y][x] = -1
                while stack:
                    cx, cy = stack.pop()
                    pts.append((cx, cy))
                    for dy in (-2, -1, 0, 1, 2):
                        for dx in (-2, -1, 0, 1, 2):
                            nx, ny = cx + dx, cy + dy
                            if 0 <= nx < w and 0 <= ny < h and glass[ny][nx] and not label[ny][nx]:
                                label[ny][nx] = -1
                                stack.append((nx, ny))
                found.append(pts)
    found.sort(key=lambda pts: (min(p[0] for p in pts) // 48, min(p[1] for p in pts)))
    out = [0] * (w * h)
    for n, pts in enumerate(found):
        for (x, y) in pts:
            out[y * w + x] = n + 1
    return out, len(found)


NAVY = [(14, 10, 14), (28, 30, 44), (46, 52, 72), (70, 80, 108)]
CYAN = [(110, 240, 240), (40, 140, 150)]
SCARF = [(186, 48, 52), (112, 28, 34), (232, 104, 92)]


def shinobi(img, step, running):
    """The runner as a shinobi: a round hood over the spiked hair, the white
    eye band to the cyan of the brand, every bit of skin under the eyes, tank,
    trousers and arms, to a navy garb, and a red scarf knotted at the neck
    that hangs when standing and streams back when running."""
    img = img.copy()
    px = img.load()
    w, h = img.size
    top = img.getbbox()[1]
    head = top + 13
    hair = {(74, 140, 216), (44, 71, 190)}
    # Three cloths, each keeping the source light and shade: a slate
    # tunic for the white tank, navy trousers for the orange ones, and dark
    # wraps for the bare arms.
    garb = {(252, 252, 252): (128, 140, 176), (160, 150, 209): (84, 94, 128),
            (236, 90, 12): (52, 58, 88), (195, 34, 16): (34, 36, 58), (66, 65, 135): (22, 22, 38),
            (177, 92, 81): (100, 104, 126), (135, 47, 59): (66, 68, 88), (117, 12, 24): (42, 42, 58)}
    # The eye band: white beside the hair, no lower than a few rows under
    # it; white elsewhere is a hand or the tank.
    tuft = [(x, y) for y in range(top, head) for x in range(w)
            if px[x, y][3] > 128 and px[x, y][:3] in hair]
    if not tuft:
        sys.exit("shinobi: no hair in a frame")
    hx0, hx1 = min(p[0] for p in tuft) - 2, max(p[0] for p in tuft) + 2
    hy1 = max(p[1] for p in tuft)
    eyes = {(x, y) for y in range(top, hy1 + 4) for x in range(hx0, hx1 + 1)
            if px[x, y][3] > 128 and px[x, y][:3] == (252, 252, 252)}
    if not eyes:
        sys.exit("shinobi: no eye band in a frame")
    ey = min(p[1] for p in eyes)
    eyes = {p for p in eyes if p[1] <= ey + 1}
    x0, x1 = min(p[0] for p in eyes), max(p[0] for p in eyes)
    # The skull: the face skin and the band from the band up, without
    # the spikes of hair above it.
    face = [(x, y) for y in range(ey - 4, ey + 2) for x in range(hx0, x1 + 1)
            if px[x, y][3] > 128 and px[x, y][:3] in garb]
    sx0 = min([p[0] for p in face] + [x0]) - 1
    for y in range(h):
        for x in range(w):
            r, g, b, a = px[x, y]
            c = (r, g, b)
            if a < 128 or c in hair:
                px[x, y] = (0, 0, 0, 0)
            elif (x, y) in eyes:
                px[x, y] = CYAN[0] + (255,)
            elif y <= ey + 1 and c == (160, 150, 209) and sx0 <= x <= x1 + 1:
                px[x, y] = CYAN[1] + (255,)
            elif c in garb and (y > ey or not sx0 <= x <= x1 + 1):
                px[x, y] = garb[c] + (255,)
    # The hood: a cap over the skull from the band left to its right
    # edge, seven rows tall, with a lit crown and a dark rim, and every
    # pixel under it above the band is cloth.
    cx, rx = (sx0 + x1 + 1) / 2, (x1 + 2 - sx0) / 2 + 0.5
    cy, ry = ey + 0.5, 7
    for y in range(ey - 7, ey + 1):
        for x in range(int(cx - rx) - 1, int(cx + rx) + 2):
            if not (0 <= x < w and 0 <= y < h) or (x, y) in eyes:
                continue
            d = ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2
            if d > 1:
                continue
            if y == ey and px[x, y][3] and px[x, y][:3] in CYAN:
                continue
            lit = (x - cx) / rx + (y - cy) / ry < -0.9
            px[x, y] = (NAVY[0] if d > 0.7 else NAVY[3] if lit else NAVY[2]) + (255,)
    # Below the band at the face: the mask, a shade of the hood.
    for y in range(ey + 1, ey + 5):
        for x in range(sx0, x1 + 2):
            if 0 <= x < w and px[x, y][3] and px[x, y][:3] not in CYAN:
                px[x, y] = NAVY[1] + (255,)
    nx, ny = x0 - 2, ey + 4
    for i in range(10 if running else 7):
        if running:
            x, y = sx0 - 1 - i, ny + i // 3 + (1 if (i + step) % 4 < 2 else 0)
        else:
            x, y = nx - 1 - i // 4, ny + 1 + i
        for k, c in ((0, SCARF[2] if i < 2 else SCARF[0]), (1, SCARF[1])):
            if 0 <= x < w and 0 <= y + k < h and px[x, y + k][3] == 0:
                px[x, y + k] = c + (255,)
    for x in range(nx, x1 + 1):
        if px[x, ny][3]:
            px[x, ny] = SCARF[0] + (255,)
    return img


def main():
    os.makedirs(OUT, exist_ok=True)
    for n in ("bg-1", "bg-2", "bg-3"):
        write(n.replace("bg-", "sky-"), load(n + ".png"))
    t = towers()
    write("towers", t, dark=unlit)
    grid, n = rooms(t)
    write("towers-rooms", None, plain=(grid, t.size))
    walk = load("catwalk-tiles.png")
    write("catwalk", walk.crop((0, 16, 48, 58)))
    write("strut", walk.crop((32, 56, 150, 112)))
    for name in ("control-box-1", "control-box-2", "control-box-3", "hotel-sign", "antenna"):
        write(name, load(name + ".png"))
    write("monitor", strip([load(f"monitor-face-{i}.png") for i in range(1, 5)]), frames=4)
    write("neon", strip([load(f"banner-big-{i}.png") for i in range(1, 5)]), frames=4)
    write("scroll", strip([load(f"banner-scroll-{i}.png") for i in range(1, 5)]), frames=4)
    write("lamp", strip([load(f"lights{i}.png") for i in range(1, 5)]), frames=4)
    write("market", strip([load(f"banner-sushi-{i}.png") for i in range(1, 4)]), frames=3)
    write("board", strip([load(f"board-{i}.png") for i in range(1, 5)]), frames=4)
    write("busy", strip([load(f"busy-{i}.png") for i in range(1, 5)]), frames=4)
    # The keeper is the android at rest: the pack other two idle frames
    # draw and aim its rifle, which a shopkeeper has no business doing, so
    # its idle is the first frame and that frame breathing out.
    keeper = load("cop1.png")
    write("vendor", strip([keeper, breathe(keeper, 30)]), frames=2)
    write("hero-idle", strip([shinobi(load(f"Idle{i}.png"), i, False) for i in range(1, 5)]), frames=4)
    write("hero-run", strip([shinobi(load(f"Run{i}.png"), i, True) for i in range(1, 9)]), frames=8)
    print(f"baked: {n} windows in {GROUPS} groups")


if __name__ == "__main__":
    main()
