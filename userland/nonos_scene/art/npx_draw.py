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
"""Pixel images drawn in code and written as .npx, the palette-indexed,
run-length format nonos_scene reads (its npx/ reader names the layout).
Standard library only: the art is computed, not loaded from any file.

A Pic is a grid of RGB tuples or None (clear). write() turns it into an
.npx, frames side by side, with an unlit twin for each colour `dark` names.
"""

import struct


class Pic:
    def __init__(self, w, h):
        self.w, self.h = w, h
        self.px = [[None] * w for _ in range(h)]

    def set(self, x, y, c):
        if 0 <= x < self.w and 0 <= y < self.h:
            self.px[y][x] = c

    def get(self, x, y):
        return self.px[y][x] if 0 <= x < self.w and 0 <= y < self.h else None

    def rect(self, x0, y0, x1, y1, c):
        """Fill [x0, x1) by [y0, y1)."""
        for y in range(max(0, y0), min(self.h, y1)):
            row = self.px[y]
            for x in range(max(0, x0), min(self.w, x1)):
                row[x] = c

    def put(self, other, ox, oy):
        """Draw `other` over this one, its clear pixels showing through."""
        for y in range(other.h):
            for x in range(other.w):
                c = other.px[y][x]
                if c is not None:
                    self.set(ox + x, oy + y, c)


def outline(pic, c):
    """A pixel of `c` round everything drawn, where the pic is clear: a
    figure set apart from whatever stands behind it."""
    edge = [(x, y) for y in range(pic.h) for x in range(pic.w) if pic.px[y][x] is None and any(
        pic.get(x + dx, y + dy) not in (None, c) for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)))]
    for x, y in edge:
        pic.px[y][x] = c
    return pic


def strip(frames):
    """Frames of one size, side by side."""
    out = Pic(frames[0].w * len(frames), frames[0].h)
    for i, f in enumerate(frames):
        out.put(f, i * f.w, 0)
    return out


def encode(pic, frames=1, dark=None, first=()):
    """The .npx bytes of `pic`. `first` colours open the palette in that
    order (colours a reader recolours); `dark` maps a colour to its unlit
    twin, or to itself."""
    colours = list(first)
    idx = []
    for row in pic.px:
        for c in row:
            if c is None:
                idx.append(0)
                continue
            if c not in colours:
                colours.append(c)
            idx.append(colours.index(c) + 1)
    if dark is not None:
        for c in list(colours):
            if dark(c) not in colours:
                colours.append(dark(c))
    if len(colours) > 255:
        raise ValueError(f"{len(colours)} colours, more than an .npx holds")
    out = bytearray(b"NPX1") + struct.pack("<HHBB", pic.w, pic.h, frames, len(colours))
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
    return bytes(out)


def encode_plain(values, w, h):
    """An .npx with no palette whose indices are numbers, not colours (the
    towers' window map)."""
    if max(values) > 255:
        raise ValueError("a value past 255, more than an .npx holds")
    out = bytearray(b"NPX1") + struct.pack("<HHBB", w, h, 1, 0) + b"\x00"
    k = 0
    while k < len(values):
        run = 1
        while k + run < len(values) and run < 255 and values[k + run] == values[k]:
            run += 1
        out += bytes((run, values[k]))
        k += run
    return bytes(out)


def write(path, pic, frames=1, dark=None, first=()):
    with open(path, "wb") as f:
        f.write(encode(pic, frames, dark, first))


def rng(seed):
    """A small deterministic generator: the same art on every run."""
    state = [seed * 2654435761 % 2**32 or 1]

    def next_below(n):
        x = state[0]
        x ^= (x << 13) & 0xFFFFFFFF
        x ^= x >> 17
        x ^= (x << 5) & 0xFFFFFFFF
        state[0] = x
        return x % n

    return next_below
