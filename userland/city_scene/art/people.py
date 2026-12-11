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
"""The people of the City street, drawn here in code for NØNOS: a worker in a
work jacket and trousers, a visor across the eyes and a tool belt, in an
eight-frame run and a four-frame breath at rest; a builder is the same
under a hard hat with a brim. Each figure is limbs stroked between the
joints of a small skeleton, the far arm and leg in shade.

The palette opens with the six colours city_scene dress.rs recolours per
agent, in its order: jacket and shade, trousers and shade, hair (or hat)
and shade. Writes baked/worker-run, worker-idle, builder-run, builder-idle.

Run from this directory: python3 -I people.py
"""

import importlib.util
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("npx_draw", os.path.join(HERE, "../../nonos_scene/art/npx_draw.py"))
npx = importlib.util.module_from_spec(spec)
spec.loader.exec_module(npx)

ROLES = [(252, 252, 252), (160, 150, 209), (236, 90, 12), (195, 34, 16), (74, 140, 216), (44, 71, 190)]
JACKET, JACKET_SH, LEGS, LEGS_SH, HAIR, HAIR_SH = ROLES
SKIN, SKIN_SH = (214, 160, 128), (160, 108, 88)
VISOR, BOOT, BELT, BUCKLE = (120, 232, 255), (24, 26, 36), (40, 34, 30), (200, 176, 96)
FRAME, GROUND = 80, 79
# Round each figure, so it stands in front of the lit windows behind it.
OUTLINE = (6, 8, 14)


def dot(p, x, y, r, c):
    for dy in range(-r, r + 1):
        for dx in range(-r, r + 1):
            if dx * dx + dy * dy <= r * r + r:
                p.set(round(x + dx), round(y + dy), c)


def limb(p, a, b, r, c):
    """A stroke `r` thick from joint `a` to joint `b`."""
    n = max(1, int(math.hypot(b[0] - a[0], b[1] - a[1]) * 2))
    for i in range(n + 1):
        t = i / n
        dot(p, a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, r, c)


def bend(origin, length, deg):
    """The joint `length` from `origin` at `deg` from straight down, forward positive."""
    r = math.radians(deg)
    return (origin[0] + length * math.sin(r), origin[1] + length * math.cos(r))


def figure(phase, running, hat):
    """One frame: `phase` 0..1 through the stride or the breath."""
    p = npx.Pic(FRAME, FRAME)
    s = math.sin(phase * 2 * math.pi)
    lift = abs(math.cos(phase * 2 * math.pi)) * 2 if running else 0
    breath = 1 if not running and phase >= 0.5 else 0
    hip = (38, GROUND - 25 - lift)
    neck = (40 if running else 38, hip[1] - 19 + breath)
    swing = 38 * s if running else 3
    legs = [(-swing, LEGS_SH), (swing, LEGS)]
    arms = [(swing * 0.9, JACKET_SH), (-swing * 0.9, JACKET)]
    for deg, c in legs[:1] + arms[:1] + legs[1:]:
        if c in (LEGS, LEGS_SH):
            knee = bend(hip, 12, deg)
            fold = max(0.0, -deg) * 1.2 + (10 if running else 0)
            foot = bend(knee, 12, deg - fold)
            if not running:
                foot = (knee[0], GROUND - 2)
            limb(p, hip, knee, 4, c)
            limb(p, knee, foot, 3, c)
            limb(p, (foot[0] - 1, foot[1] + 1), (foot[0] + 4, foot[1] + 1), 1, BOOT)
        else:
            elbow = bend(neck, 10, deg)
            hand = bend(elbow, 9, deg - (30 if running else 10))
            limb(p, neck, elbow, 3, c)
            limb(p, elbow, hand, 2, c)
            dot(p, hand[0], hand[1], 1, SKIN_SH if c == JACKET_SH else SKIN)
    limb(p, (hip[0], hip[1] - 2), neck, 6, JACKET)
    limb(p, (hip[0] - 3, hip[1] - 4), (neck[0] - 3, neck[1] + 2), 1, JACKET_SH)
    limb(p, (hip[0] - 4, hip[1] - 1), (hip[0] + 5, hip[1] - 1), 1, BELT)
    p.set(round(hip[0] + 3), round(hip[1] - 1), BUCKLE)
    for deg, c in arms[1:]:
        elbow = bend(neck, 10, deg)
        hand = bend(elbow, 9, deg - (30 if running else 10))
        limb(p, neck, elbow, 3, c)
        limb(p, elbow, hand, 2, c)
        dot(p, hand[0], hand[1], 1, SKIN)
    head = (neck[0] + 1, neck[1] - 8)
    dot(p, head[0], head[1], 5, SKIN)
    dot(p, head[0] - 2, head[1] + 1, 2, SKIN_SH)
    if hat:
        for y in range(-7, -1):
            half = 6 if y > -6 else 4
            p.rect(round(head[0] - half), round(head[1] + y), round(head[0] + half + 1), round(head[1] + y + 1), HAIR)
        p.rect(round(head[0] - 8), round(head[1] - 2), round(head[0] + 9), round(head[1] - 1), HAIR_SH)
    else:
        for y in range(-6, 0):
            for x in range(-6, 4 - max(0, y + 3)):
                if (x * x) / 36 + (y * y) / 36 <= 1.1:
                    p.set(round(head[0] + x), round(head[1] + y), HAIR if y < -3 else HAIR_SH)
    p.rect(round(head[0]), round(head[1] - 1), round(head[0] + 6), round(head[1] + 1), VISOR)
    return npx.outline(p, OUTLINE)


def main():
    out = os.path.join(HERE, "baked")
    for hat, who in ((False, "worker"), (True, "builder")):
        run = [figure(i / 8, True, hat) for i in range(8)]
        idle = [figure(i / 4, False, hat) for i in range(4)]
        npx.write(os.path.join(out, f"{who}-run.npx"), npx.strip(run), frames=8, first=ROLES)
        npx.write(os.path.join(out, f"{who}-idle.npx"), npx.strip(idle), frames=4, first=ROLES)


if __name__ == "__main__":
    main()
