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

"""The PNG decoder, against images written here with each scanline filter;
nothing here boots. Run with
python3 -m unittest discover -s tools/nonos_selftest -p 'test_*.py'."""

import os
import struct
import sys
import unittest
import zlib

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from nonos_selftest import frame, png  # noqa: E402


def _chunk(kind, body):
    crc = zlib.crc32(kind + body) & 0xFFFFFFFF
    return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", crc)


def _filter(kind, line, prev, bpp):
    out = bytearray(len(line))
    for x in range(len(line)):
        a = line[x - bpp] if x >= bpp else 0
        b, c = prev[x], (prev[x - bpp] if x >= bpp else 0)
        pred = (0, a, b, (a + b) >> 1, png._paeth(a, b, c))[kind]
        out[x] = (line[x] - pred) & 255
    return bytes(out)


def encode(w, h, rgb, alpha=False, filters=(0, 1, 2, 3, 4), depth=8, interlace=0):
    """A PNG of `rgb`, its rows filtered in turn by `filters`."""
    bpp = 4 if alpha else 3
    src = rgb if not alpha else b"".join(rgb[i:i + 3] + b"\x80" for i in range(0, len(rgb), 3))
    raw, prev = bytearray(), bytes(w * bpp)
    for y in range(h):
        line = src[y * w * bpp:(y + 1) * w * bpp]
        kind = filters[y % len(filters)]
        raw += bytes([kind]) + _filter(kind, line, prev, bpp)
        prev = line
    head = struct.pack(">IIBBBBB", w, h, depth, 6 if alpha else 2, 0, 0, interlace)
    return (png.SIGNATURE + _chunk(b"IHDR", head) + _chunk(b"IDAT", zlib.compress(bytes(raw)))
            + _chunk(b"IEND", b""))


def gradient(w, h):
    return bytes((x * 7 + y * 3 + c * 50) & 255 for y in range(h) for x in range(w) for c in range(3))


class Png(unittest.TestCase):
    def test_every_filter_decodes_to_the_pixels_written(self):
        rgb = gradient(17, 10)
        for f in range(5):
            self.assertEqual(png.read_png(encode(17, 10, rgb, filters=(f,))), (17, 10, rgb), f)
        self.assertEqual(png.read_png(encode(17, 10, rgb)), (17, 10, rgb))

    def test_rgba_drops_alpha(self):
        rgb = gradient(5, 4)
        self.assertEqual(png.read_png(encode(5, 4, rgb, alpha=True)), (5, 4, rgb))

    def test_what_qemu_never_writes_is_refused(self):
        rgb = gradient(4, 4)
        for bad in (encode(4, 4, rgb, depth=16), encode(4, 4, rgb, interlace=1),
                    b"P6 1 1 255\n\0\0\0", encode(4, 4, rgb)[:-30]):
            with self.assertRaises(ValueError):
                png.read_png(bad)

    def test_dark_reads_a_png(self):
        self.assertIn("one colour", frame.dark(encode(40, 30, bytes(40 * 30 * 3))))
        self.assertIsNone(frame.dark(encode(40, 30, gradient(40, 30))))


if __name__ == "__main__":
    unittest.main()
