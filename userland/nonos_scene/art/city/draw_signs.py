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
"""The moving signs of the street, drawn here in code for NØNOS with the face
and panels of draw_props.py: the banner of the sign tower, the almanac and
the market scrolling banners, the street lamp, and the jobs board with
its chasing lights. Each keeps the size and frames the street reads: the
board frame 0 shows its lit brackets and frame 2 is blank, its screen 64
pixels wide from x 14, with the ticker band 6 pixels down.

Run from this directory: python3 -I draw_signs.py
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
props = load("draw_props", "draw_props.py")
box, text = props.box, props.text
CYAN, MAGENTA, AMBER, ICE = props.CYAN, props.MAGENTA, props.AMBER, props.ICE
STEEL, EDGE, DEEP = props.STEEL, props.EDGE, props.DEEP


def neon(f):
    """The banner of the sign tower: NØNOS down a lit tube, a light running it."""
    p = npx.Pic(35, 92)
    box(p, 4, 0, 31, 92, DEEP)
    p.rect(6, 2, 29, 90, (40, 16, 44))
    props.mark(p, 13, 7, MAGENTA, 2, down=True)
    p.rect(6, 2 + f * 22, 8, 12 + f * 22, ICE)
    p.rect(27, 2 + ((f + 2) % 4) * 22, 29, 12 + ((f + 2) % 4) * 22, CYAN)
    return p


def scroll(f):
    """The banner of the almanac: lines that climb a frame at a time."""
    p = npx.Pic(13, 47)
    box(p, 0, 0, 13, 47, DEEP)
    for y in range(3, 44, 4):
        n = 3 + ((y // 4 + f) * 5) % 7
        p.rect(3, y, 3 + n, y + 2, AMBER if (y // 4 + f) % 5 == 0 else CYAN)
    return p


def market(f):
    """The banner of the market: a word that slides a third along."""
    p = npx.Pic(36, 13)
    box(p, 0, 0, 36, 13, DEEP)
    text(p, 3 + f * 2, 4, "NOX "[f:] + "NOX "[:f], AMBER)
    return p


def lamp(f):
    """A street lamp: a post, an arm and a head whose glow breathes."""
    p = npx.Pic(55, 68)
    p.rect(26, 8, 29, 68, STEEL)
    p.rect(26, 8, 27, 68, EDGE)
    p.rect(14, 6, 42, 9, STEEL)
    glow = [ICE, (190, 230, 255), (160, 214, 250), (190, 230, 255)][f]
    for x0 in (10, 38):
        p.rect(x0, 9, x0 + 8, 12, EDGE)
        p.rect(x0 + 1, 12, x0 + 7, 14, glow)
    p.rect(22, 62, 33, 68, STEEL)
    return p


def board(f):
    """The jobs board: a screen in a frame on two legs, the NØNOS mark in
    brackets on it; frame 0 lit, 2 blank (those of the ticker), 1 and 3 dim."""
    p = npx.Pic(90, 60)
    box(p, 10, 0, 82, 44)
    p.rect(14, 3, 78, 41, DEEP)
    if f != 2:
        c = CYAN if f == 0 else (30, 96, 118)
        for x0, flip in ((18, False), (68, True)):
            p.rect(x0, 16, x0 + 6, 18, c)
            p.rect(x0 + (4 if flip else 0), 16, x0 + (6 if flip else 2), 36, c)
            p.rect(x0, 34, x0 + 6, 36, c)
        props.mark(p, 31, 23, ICE if f == 0 else (110, 150, 176))
    p.rect(20, 44, 24, 60, STEEL)
    p.rect(68, 44, 72, 60, STEEL)
    return p


def busy(f):
    """The chasing lights of the board: four bulbs, one lit in turn."""
    p = npx.Pic(43, 24)
    box(p, 0, 4, 43, 20, DEEP)
    for i in range(4):
        p.rect(5 + i * 9, 9, 11 + i * 9, 15, AMBER if i == f else (70, 52, 30))
    return p


def main():
    out = os.path.join(HERE, "baked")
    for name, draw, n in (("neon", neon, 4), ("scroll", scroll, 4), ("market", market, 3),
                          ("lamp", lamp, 4), ("board", board, 4), ("busy", busy, 4)):
        npx.write(os.path.join(out, f"{name}.npx"), npx.strip([draw(f) for f in range(n)]), frames=n)


if __name__ == "__main__":
    main()
