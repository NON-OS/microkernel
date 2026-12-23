# NØNOS Operating System
# Copyright (C) 2026 NØNOS Contributors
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
"""Prepare the art of the boot screens from the source images beside this
file (source/*.jpg) into the NXA files src/display/tui/nxa.rs decodes:

    menu.nxa    the boot menu
    load.nxa    the loading screen, its mark unlit
    mark.nxa    the rectangle of the loading screen at MARK, its mark lit
    setup.nxa   kernel setup

The output is a function of the sources and this file, so
`make_art.py --check` rebuilds it and fails when the committed files differ
or the art grows past BUDGET. `--fixture DIR` writes the small scene the host
tests of the decoder damage. Needs numpy and Pillow."""

import argparse
import os
import struct
import sys

import numpy as np
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
# Every byte of art the loader embeds, all files together.
BUDGET = 640 * 1024
# The quality of the DCT coefficients, as in the IJG scale.
QUALITY = 40
SIZE = (1920, 1080)
# The rectangle the mark lights in: left, top, right, bottom. MARK in
# src/display/tui/screen/load.rs is the same one.
MARK = (660, 300, 1260, 660)

ZZ = np.array([0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48,
               41, 34, 27, 20, 13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15,
               23, 30, 37, 44, 51, 58, 59, 52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63])
QL = np.array([16, 11, 10, 16, 24, 40, 51, 61, 12, 12, 14, 19, 26, 58, 60, 55, 14, 13, 16, 24, 40,
               57, 69, 56, 14, 17, 22, 29, 51, 87, 80, 62, 18, 22, 37, 56, 68, 109, 103, 77, 24,
               35, 55, 64, 81, 104, 113, 92, 49, 64, 78, 87, 103, 121, 120, 101, 72, 92, 95, 98,
               112, 100, 103, 99])
QC = np.array([17, 18, 24, 47, 99, 99, 99, 99, 18, 21, 26, 66, 99, 99, 99, 99, 24, 26, 56, 99, 99,
               99, 99, 99, 47, 66, 99, 99, 99, 99, 99, 99] + [99] * 32)
BASIS = np.array([[(np.sqrt(1 / 8) if k == 0 else 0.5) * np.cos((2 * n + 1) * k * np.pi / 16)
                   for n in range(8)] for k in range(8)])


def quantisers(base, q):
    s = 5000 / q if q < 50 else 200 - 2 * q
    return np.clip((base * s + 50) // 100, 1, 255).astype(np.int64)


class Bits:
    def __init__(self):
        self.out, self.acc, self.n = bytearray(), 0, 0

    def put(self, v, n):
        self.acc, self.n = (self.acc << n) | v, self.n + n
        while self.n >= 8:
            self.n -= 8
            self.out.append((self.acc >> self.n) & 255)
        self.acc &= (1 << self.n) - 1

    def ue(self, v):
        v += 1
        n = v.bit_length()
        self.put(0, n - 1)
        self.put(v, n)

    def se(self, v):
        self.ue(2 * v - 1 if v > 0 else -2 * v)

    def done(self):
        if self.n:
            self.put(0, 8 - self.n)
        return bytes(self.out)


def load(name, size=SIZE):
    im = Image.open(os.path.join(HERE, "source", name)).convert("RGB")
    if im.size != size:
        sys.exit(f"make_art: {name} is {im.size}, not {size}")
    return np.asarray(im)


def coefficients(rgb):
    """The quantised DCT blocks of the three planes, padded to macroblocks."""
    h, w = rgb.shape[:2]
    H, W = -(-h // 16) * 16, -(-w // 16) * 16
    rgb = np.pad(rgb, ((0, H - h), (0, W - w), (0, 0)), mode="edge").astype(np.float64)
    r, g, b = rgb[..., 0], rgb[..., 1], rgb[..., 2]
    y = 0.299 * r + 0.587 * g + 0.114 * b
    cb = 128 - 0.168736 * r - 0.331264 * g + 0.5 * b
    cr = 128 + 0.5 * r - 0.418688 * g - 0.081312 * b

    def half(p):
        return p.reshape(H // 2, 2, W // 2, 2).mean(axis=(1, 3))

    def blocks(p, q):
        ph, pw = p.shape
        t = (p - 128).reshape(ph // 8, 8, pw // 8, 8).transpose(0, 2, 1, 3)
        d = np.einsum("ij,abjk,lk->abil", BASIS, t, BASIS, optimize=False)
        return np.rint(d.reshape(ph // 8, pw // 8, 64) / q).astype(np.int64)

    ql, qc = quantisers(QL, QUALITY), quantisers(QC, QUALITY)
    return blocks(y, ql), blocks(half(cb), qc), blocks(half(cr), qc), ql, qc


def block(bits, blk, pred):
    z = blk[ZZ]
    bits.se(int(z[0] - pred))
    nz = np.nonzero(z[1:])[0]
    bits.ue(len(nz))
    last = 0
    for i in nz:
        bits.ue(int(i - last))
        bits.se(int(z[1 + i]))
        last = i + 1
    return int(z[0])


def macroblock(bits, c, mx, my, pred):
    y, cb, cr = c[:3]
    for dy in (0, 1):
        for dx in (0, 1):
            pred[0] = block(bits, y[2 * my + dy, 2 * mx + dx], pred[0])
    pred[1] = block(bits, cb[my, mx], pred[1])
    pred[2] = block(bits, cr[my, mx], pred[2])


def image(rgb):
    c = coefficients(rgb)
    bits, pred = Bits(), [0, 0, 0]
    mh, mw = c[1].shape[:2]
    for my in range(mh):
        for mx in range(mw):
            macroblock(bits, c, mx, my, pred)
    body = bits.done()
    head = b"NXA1" + struct.pack("<HH", rgb.shape[1], rgb.shape[0])
    head += bytes(c[3][ZZ].tolist()) + bytes(c[4][ZZ].tolist())
    return head + struct.pack("<I", len(body)) + body


def build():
    mark = (MARK[2] - MARK[0], MARK[3] - MARK[1])
    return {"menu.nxa": image(load("menu.jpg")), "load.nxa": image(load("load.jpg")),
            "mark.nxa": image(load("mark.jpg", mark)), "setup.nxa": image(load("setup.jpg"))}


def fixture():
    """A 50 by 37 scene, neither side a multiple of 16: ramps, an edge and
    a saturated corner."""
    y, x = np.mgrid[0:37, 0:50]
    rgb = np.stack([x * 5, y * 6, np.where(x > y, 200, 20)], axis=2)
    rgb[:8, :8] = (102, 255, 255)
    return rgb.astype(np.uint8)


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--check", action="store_true", help="fail when the committed art differs")
    ap.add_argument("--fixture", metavar="DIR", help="write scene.nxa and scene.rgb there")
    a = ap.parse_args()
    if a.fixture:
        open(os.path.join(a.fixture, "scene.nxa"), "wb").write(image(fixture()))
        open(os.path.join(a.fixture, "scene.rgb"), "wb").write(fixture().tobytes())
        return
    out = build()
    total = sum(len(b) for b in out.values())
    stale = [n for n, b in out.items()
             if not os.path.exists(os.path.join(HERE, n)) or open(os.path.join(HERE, n), "rb").read() != b]
    for n, b in out.items():
        print(f"{n} {len(b)} bytes")
    print(f"total {total} bytes, budget {BUDGET}")
    if total > BUDGET:
        sys.exit("make_art: the art is over its budget")
    if a.check:
        if stale:
            sys.exit("make_art: stale, run make_art.py: " + " ".join(stale))
        return
    for n, b in out.items():
        open(os.path.join(HERE, n), "wb").write(b)


if __name__ == "__main__":
    main()
