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
"""The still props of the street, drawn here in code for NØNOS: the console
antenna, monitor and control boxes, and the sign of the hotel, each at the
size and frames the street reads. draw_signs.py draws the moving signs
with the face and panels here.

Run from this directory: python3 -I draw_props.py
"""

import importlib.util
import os

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("npx_draw", os.path.join(HERE, "../npx_draw.py"))
npx = importlib.util.module_from_spec(spec)
spec.loader.exec_module(npx)

STEEL, EDGE, DEEP, PANEL = (30, 38, 56), (74, 92, 120), (12, 14, 24), (20, 24, 38)
CYAN, MAGENTA, AMBER, ICE = (70, 230, 255), (255, 96, 208), (255, 190, 72), (214, 242, 255)
# A 3x5 face: each row 3 bits, top first.
FONT = {"A": "010101111101101", "B": "110101110101110", "E": "111100110100111",
        "H": "101101111101101", "J": "001001001101010", "L": "100100100100111",
        "N": "000111101101101", "O": "111101101101111", "S": "011100010001110",
        "T": "111010010010010", "X": "101101010101101", "0": "111101101101111",
        " ": "000000000000000"}


# A 5x7 face for the NØNOS mark: Ø is the O with its slash.
MARK = {"N": ["10001", "11001", "10101", "10011", "10001", "10001", "10001"],
        "O": ["01110", "10001", "10001", "10001", "10001", "10001", "01110"],
        "Ø": ["01111", "10011", "10101", "10101", "10101", "11001", "11110"],
        "S": ["01111", "10000", "10000", "01110", "00001", "00001", "11110"]}


def mark(p, x, y, c, k=1, down=False):
    """NØNOS in the 5x7 face at `k` times, across or `down`."""
    for i, ch in enumerate("NØNOS"):
        ox, oy = (x, y + i * 8 * k) if down else (x + i * 6 * k, y)
        for r, row in enumerate(MARK[ch]):
            for col, bit in enumerate(row):
                if bit == "1":
                    p.rect(ox + col * k, oy + r * k, ox + (col + 1) * k, oy + (r + 1) * k, c)


def text(p, x, y, word, c, k=1):
    for i, ch in enumerate(word):
        bits = FONT[ch]
        for r in range(5):
            for col in range(3):
                if bits[r * 3 + col] == "1":
                    p.rect(x + (i * 4 + col) * k, y + r * k, x + (i * 4 + col + 1) * k, y + (r + 1) * k, c)


def box(p, x0, y0, x1, y1, fill=PANEL):
    p.rect(x0, y0, x1, y1, fill)
    p.rect(x0, y0, x1, y0 + 1, EDGE)
    p.rect(x0, y0, x0 + 1, y1, EDGE)
    p.rect(x1 - 1, y0, x1, y1, DEEP)
    p.rect(x0, y1 - 1, x1, y1, DEEP)


def antenna():
    p = npx.Pic(22, 96)
    p.rect(10, 4, 12, 96, STEEL)
    p.rect(10, 4, 11, 96, EDGE)
    for y in range(12, 90, 10):
        p.rect(6, y, 16, y + 1, STEEL)
    p.rect(4, 20, 18, 22, EDGE)
    p.rect(9, 0, 13, 4, ICE)
    box(p, 6, 84, 16, 96)
    return p


def monitor():
    frames = []
    for f in range(4):
        p = npx.Pic(21, 18)
        box(p, 0, 0, 21, 15)
        p.rect(2, 2, 19, 13, DEEP)
        for row in range(3):
            n = (f * 3 + row * 5) % 12 + 2
            p.rect(3, 3 + row * 3, 3 + n, 4 + row * 3, CYAN if row != f % 3 else ICE)
        p.rect(9, 15, 12, 18, STEEL)
        frames.append(p)
    return npx.strip(frames)


def control(w, h, lights):
    p = npx.Pic(w, h)
    box(p, 0, 2, w, h)
    p.rect(2, 0, w - 2, 2, STEEL)
    for i in range(lights):
        p.rect(3 + i * 4, 5, 5 + i * 4, 7, (CYAN, AMBER, MAGENTA)[i % 3])
    for y in range(10, h - 3, 3):
        p.rect(3, y, w - 3, y + 1, STEEL)
    return p


def hotel():
    p = npx.Pic(68, 35)
    box(p, 0, 0, 68, 30, DEEP)
    p.rect(2, 2, 66, 28, MAGENTA)
    p.rect(4, 4, 64, 26, DEEP)
    text(p, 15, 8, "HOTEL", MAGENTA, 2)
    p.rect(14, 30, 16, 35, STEEL)
    p.rect(52, 30, 54, 35, STEEL)
    return p


def main():
    out = os.path.join(HERE, "baked")
    npx.write(os.path.join(out, "antenna.npx"), antenna())
    npx.write(os.path.join(out, "monitor.npx"), monitor(), frames=4)
    for i, (w, h, n) in enumerate([(32, 30, 3), (17, 27, 2), (62, 30, 6)]):
        npx.write(os.path.join(out, f"control-box-{i + 1}.npx"), control(w, h, n))
    npx.write(os.path.join(out, "hotel-sign.npx"), hotel())


if __name__ == "__main__":
    main()
