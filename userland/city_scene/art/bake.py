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

"""Bake the art of the City street from the Warped City sources the terminal
already carries (../../nonos_scene/art/city/src, by Luis Zuno, public
domain) into the palette-indexed images city_scene reads (baked/*.npx),
in the format nonos_scene bake writes and its reader checks.

Run from this directory with Pillow installed; commit baked/ with it.

- tower-0 .. tower-6: the pack towers, cut apart from its tile map and
  each kept once, every window pane with an unlit twin so a tower
  windows can be dark;
- worker-run, worker-idle: the runner of the pack as a worker, its palette
  opened with six colours the street gives each agent (jacket and shade,
  trousers and shade, hair and shade);
- builder-run, builder-idle: the same worker under a hard hat, the hat
  in the two hair colours, so the hat of a builder is its own colour too.

The keeper of the hall is the terminal (`vendor`), read from there.
"""

import json
import os
import struct
import sys

from PIL import Image

SRC = "../../nonos_scene/art/city/src"
OUT = "baked"
GLASS = {(65, 128, 99), (209, 247, 186), (110, 196, 108), (70, 172, 120),
         (165, 236, 150), (37, 237, 207), (25, 78, 67)}
# The runner cloth and hair, in the order the street recolours them.
ROLES = [(252, 252, 252), (160, 150, 209), (236, 90, 12), (195, 34, 16),
         (74, 140, 216), (44, 71, 190)]
EYE = (236, 240, 248)


def load(name):
    return Image.open(os.path.join(SRC, name)).convert("RGBA")


def unlit(c):
    if c not in GLASS:
        return c
    l = (c[0] * 0.2 + c[1] * 0.7 + c[2] * 0.1) / 255
    return (int(8 + 20 * l), int(22 + 40 * l), int(28 + 40 * l))


def write(name, img, frames=1, dark=None, first=()):
    """img (RGBA) as name.npx; the colours in `first` open the palette."""
    w, h = img.size
    colours = list(first)
    idx = []
    px = img.load()
    for y in range(h):
        for x in range(w):
            p = px[x, y]
            if p[3] < 128:
                idx.append(0)
                continue
            c = p[:3]
            if c not in colours:
                colours.append(c)
            idx.append(colours.index(c) + 1)
    if dark is not None:
        for c in list(colours):
            if dark(c) not in colours:
                colours.append(dark(c))
    if len(colours) > 255:
        sys.exit(f"{name}: {len(colours)} colours, more than an .npx holds")
    out = bytearray(b"NPX1")
    out += struct.pack("<HHBB", w, h, frames, len(colours))
    for c in colours:
        out += bytes(c)
    if dark is not None:
        out.append(1)
        out += bytes(colours.index(dark(c)) + 1 for c in colours)
    else:
        out.append(0)
    i = 0
    while i < len(idx):
        j = i
        while j < len(idx) and j - i < 255 and idx[j] == idx[i]:
            j += 1
        out += bytes((j - i, idx[i]))
        i = j
    open(os.path.join(OUT, name + ".npx"), "wb").write(out)


def strip(frames):
    w, h = frames[0].size
    s = Image.new("RGBA", (w * len(frames), h), (0, 0, 0, 0))
    for i, f in enumerate(frames):
        s.alpha_composite(f, (i * w, 0))
    return s


def skyline():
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
    return img


def towers(img):
    """The towers of the skyline, each a run of columns with something in them,
    cropped to what they hold."""
    w, h = img.size
    px = img.load()
    used = [any(px[x, y][3] > 128 for y in range(h)) for x in range(w)]
    out, x = [], 0
    while x < w:
        if not used[x]:
            x += 1
            continue
        x0 = x
        while x < w and used[x]:
            x += 1
        t = img.crop((x0, 0, x, h))
        out.append(t.crop(t.getbbox()))
    return out


def worker(img, hat):
    """The runner with its eyes kept apart from the white of its tank, and
    for a builder, the spiked hair cut to a hard hat with a brim."""
    img = img.copy()
    px = img.load()
    w, h = img.size
    top = img.getbbox()[1]
    hair = {ROLES[4], ROLES[5]}
    for y in range(h):
        for x in range(w):
            r, g, b, a = px[x, y]
            if a >= 128 and (r, g, b) == ROLES[0] and y < top + 16:
                px[x, y] = EYE + (255,)
    if not hat:
        return img
    tuft = [(x, y) for y in range(h) for x in range(w) if px[x, y][3] >= 128 and px[x, y][:3] in hair]
    x0, x1 = min(p[0] for p in tuft), max(p[0] for p in tuft)
    y1 = max(p[1] for p in tuft)
    for (x, y) in tuft:
        px[x, y] = (0, 0, 0, 0)
    for y in range(y1 - 4, y1 + 1):
        inset = max(0, 2 - (y - (y1 - 4)))
        for x in range(x0 + inset, x1 + 1 - inset):
            px[x, y] = (ROLES[4] if y < y1 - 1 else ROLES[5]) + (255,)
    for x in range(x0 - 2, x1 + 3):
        if 0 <= x < w:
            px[x, y1 + 1] = ROLES[5] + (255,)
    return img


def main():
    os.makedirs(OUT, exist_ok=True)
    seen = []
    for t in towers(skyline()):
        if t.tobytes() not in seen:
            seen.append(t.tobytes())
            write(f"tower-{len(seen) - 1}", t, dark=unlit)
    for hat, who in ((False, "worker"), (True, "builder")):
        run = [worker(load(f"Run{i}.png"), hat) for i in range(1, 9)]
        idle = [worker(load(f"Idle{i}.png"), hat) for i in range(1, 5)]
        write(f"{who}-run", strip(run), frames=8, first=ROLES)
        write(f"{who}-idle", strip(idle), frames=4, first=ROLES)


if __name__ == "__main__":
    main()
