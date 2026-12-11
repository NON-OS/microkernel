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
"""The two named figures of the street, drawn here in code for NØNOS with the
skeleton strokes of city_scene/art/people.py:

- hero-run, hero-idle: the user, a shinobi in a hood with the brand cyan
  eye band, a mask, slate tunic and navy trousers, and a red scarf that
  hangs at rest and streams back running; 80 by 80 frames, feet on the
  bottom row;
- vendor: the keeper of the hall, a stocky android at its counter, at rest and
  breathing out.

Each is outlined in a pixel of near black, so it stands in front of the
lit windows behind it.

Run from this directory: python3 -I draw_figures.py
"""

import importlib.util
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, path))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


npx = load("npx_draw", "../npx_draw.py")
people = load("people", "../../../city_scene/art/people.py")
dot, limb, bend = people.dot, people.limb, people.bend

NAVY, NAVY_SH, SLATE, SLATE_SH = (34, 40, 74), (20, 24, 48), (92, 104, 128), (60, 70, 92)
HOOD, HOOD_LIT, EYES, SCARF, SCARF_SH = (26, 30, 56), (54, 62, 104), (70, 230, 255), (226, 48, 64), (150, 24, 40)
WRAP, BOOT = (176, 182, 196), (18, 20, 30)
OUTLINE = (6, 8, 14)
METAL, METAL_LIT, METAL_SH, HEART = (150, 160, 178), (210, 218, 230), (84, 92, 110), (255, 190, 72)


def shinobi(phase, running):
    p = npx.Pic(80, 80)
    s = math.sin(phase * 2 * math.pi)
    lift = abs(math.cos(phase * 2 * math.pi)) * 2 if running else 0
    hip = (38, 79 - 24 - lift)
    neck = (41 if running else 38, hip[1] - 18 + (1 if not running and phase >= 0.5 else 0))
    swing = 40 * s if running else 4
    for deg, c in ((-swing, NAVY_SH), (swing, NAVY)):
        knee = bend(hip, 11, deg)
        foot = bend(knee, 12, deg - max(0.0, -deg) * 1.2 - (10 if running else 0)) if running else (knee[0], 77)
        limb(p, hip, knee, 3, c)
        limb(p, knee, foot, 3, c)
        limb(p, (foot[0] - 1, foot[1] + 1), (foot[0] + 4, foot[1] + 1), 1, BOOT)
    limb(p, (hip[0], hip[1] - 1), neck, 5, SLATE)
    limb(p, (hip[0] - 3, hip[1] - 3), (neck[0] - 3, neck[1] + 2), 1, SLATE_SH)
    for deg, c in ((swing * 0.9, SLATE_SH), (-swing * 0.9, SLATE)):
        elbow = bend(neck, 9, deg)
        hand = bend(elbow, 9, deg - (35 if running else 10))
        limb(p, neck, elbow, 2, c)
        limb(p, elbow, hand, 2, WRAP if c == SLATE else SLATE_SH)
    head = (neck[0] + 1, neck[1] - 8)
    dot(p, head[0], head[1], 6, HOOD)
    dot(p, head[0] - 2, head[1] - 3, 2, HOOD_LIT)
    p.rect(round(head[0] - 1), round(head[1] - 1), round(head[0] + 6), round(head[1] + 1), EYES)
    n = 12 if running else 8
    for i in range(n):
        x = head[0] - 4 - (i if running else i // 4)
        y = head[1] + 5 + (i // 3 + (1 if (i + int(phase * 8)) % 4 < 2 else 0) if running else i)
        p.set(round(x), round(y), SCARF if i > 1 else SCARF_SH)
        p.set(round(x), round(y) + 1, SCARF_SH)
    p.rect(round(head[0] - 4), round(head[1] + 4), round(head[0] + 5), round(head[1] + 6), SCARF)
    return npx.outline(p, OUTLINE)


def keeper(out):
    """The keeper: a broad frame on short legs, a lit core, a visor head."""
    p = npx.Pic(61, 64)
    y = 1 if out else 0
    for x in (24, 36):
        limb(p, (x, 44), (x, 61), 3, METAL_SH)
        p.rect(x - 4, 61, x + 5, 64, (40, 44, 56))
    p.rect(16, 22 + y, 45, 46, METAL)
    p.rect(16, 22 + y, 45, 24 + y, METAL_LIT)
    p.rect(43, 22 + y, 45, 46, METAL_SH)
    dot(p, 30, 34 + y, 4, METAL_SH)
    dot(p, 30, 34 + y, 2, HEART)
    for x, dx in ((14, -1), (47, 1)):
        limb(p, (x, 26 + y), (x + dx * 3, 40 + y), 3, METAL_SH)
    p.rect(22, 8 + y, 39, 21 + y, METAL)
    p.rect(22, 8 + y, 39, 10 + y, METAL_LIT)
    p.rect(24, 13 + y, 37, 16 + y, EYES)
    p.rect(29, 3 + y, 31, 8 + y, METAL_SH)
    p.set(30, 2 + y, HEART)
    return npx.outline(p, OUTLINE)


def main():
    out = os.path.join(HERE, "baked")
    npx.write(os.path.join(out, "hero-run.npx"), npx.strip([shinobi(i / 8, True) for i in range(8)]), frames=8)
    npx.write(os.path.join(out, "hero-idle.npx"), npx.strip([shinobi(i / 4, False) for i in range(4)]), frames=4)
    npx.write(os.path.join(out, "vendor.npx"), npx.strip([keeper(False), keeper(True)]), frames=2)


if __name__ == "__main__":
    main()
