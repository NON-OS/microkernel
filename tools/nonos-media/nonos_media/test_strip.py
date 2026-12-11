# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The consent strip read back: a band drawn as strip.rs draws it, from the
kernel font as parsed, at scale 1 and 2, reads to the exact digits; no band,
a damaged glyph and a wrong count are refused; and the code is typed with
Enter but never printed."""

import contextlib
import io
import sys
import tempfile
import unittest
from pathlib import Path

import numpy as np
from PIL import Image

from . import leaks, strip

sys.path.insert(0, str(strip.ROOT / "tools"))
sys.path.insert(0, str(strip.ROOT / "userland/capsule_install/e2e"))

FONT = strip.digits()
EDGE, TEXT, HINT = (0xF0, 0xC0, 0x40), (0xF0, 0xF0, 0xF0), (0xA8, 0xB4, 0xC8)


def draw(img, x, y, glyph, s, colour):
    for r, c in zip(*np.nonzero(glyph)):
        img[y + r * s:y + (r + 1) * s, x + c * s:x + (c + 1) * s] = colour


def render(code, s, path, size=(640, 400), marks=True):
    """A screen with the strip at the bottom, laid out as strip.rs lays it."""
    w, h = size[0] * s, size[1] * s
    img = np.full((h, w, 3), 0x20, np.uint8)
    y0 = h - 76 * s
    img[y0:] = strip.BACK
    img[y0:y0 + 2 * s] = EDGE
    block = np.ones((16, 8), bool)
    for i in range(20):
        draw(img, (16 + 8 * i) * s, y0 + 28 * s, block[1:9], s, TEXT)
    x = 16 * s
    for i in range(17):
        draw(img, x, y0 + 48 * s, block[3:6], s, HINT)
        x += 8 * s
    for d in code:
        draw(img, x, y0 + 48 * s, FONT[d], s, strip.CODE)
        x += 8 * s
    x += 28 * 8 * s
    for _ in range(6 if marks else 0):
        draw(img, x, y0 + 48 * s + 10 * s, block[:1], s, strip.CODE)
        x += 8 * s
    Image.fromarray(img).save(path)
    return img


class Typist:
    def __init__(self, png):
        self.png, self.typed, self.keys = png, "", []

    def shot(self, path):
        Path(path).write_bytes(Path(self.png).read_bytes())

    def type_text(self, text):
        self.typed += text

    def key(self, *names):
        self.keys.append(names)
        return {"return": {}}


class StripTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.png = Path(self.tmp.name) / "screen.png"

    def tearDown(self):
        self.tmp.cleanup()

    def test_the_font_parse_matches_a_known_digit(self):
        one = [0, 0x18, 0x38, 0x18, 0x18, 0x18, 0x18, 0x18, 0x7E] + [0] * 7
        want = np.array([[(r >> (7 - c)) & 1 for c in range(8)] for r in one], bool)
        self.assertTrue((FONT["1"] == want).all())
        self.assertEqual(sorted(FONT), list("0123456789"))
        self.assertEqual(strip.count(), 6)

    def test_codes_read_exactly_at_scale_one_and_two(self):
        for s in (1, 2):
            for code in ("048213", "999999", "100007", "765432", "000000"):
                with self.subTest(s=s, code=code):
                    render(code, s, self.png)
                    self.assertEqual(strip.read(self.png), code)

    def test_no_band_is_refused(self):
        Image.new("RGB", (640, 400), (0, 0, 0)).save(self.png)
        with self.assertRaisesRegex(ValueError, "no consent band"):
            strip.read(self.png)

    def test_a_band_without_a_code_is_refused(self):
        render("", 1, self.png, marks=False)
        with self.assertRaisesRegex(ValueError, "no code"):
            strip.read(self.png)

    def test_a_damaged_glyph_is_refused(self):
        for s in (1, 2):
            img = render("123456", s, self.png)
            y0 = img.shape[0] - 76 * s + 48 * s
            img[y0 + 4 * s, (16 + 19 * 8) * s] = strip.CODE
            Image.fromarray(img).save(self.png)
            with self.subTest(s=s), self.assertRaisesRegex(ValueError, "matches no digit"):
                strip.read(self.png)

    def test_a_wrong_count_is_refused(self):
        for code in ("12345", "1234567"):
            render(code, 1, self.png)
            with self.subTest(code=code), self.assertRaisesRegex(ValueError, "digits, not 6"):
                strip.read(self.png)

    def test_the_code_is_typed_and_never_printed(self):
        render("314159", 2, self.png)
        q = Typist(self.png)
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            self.assertTrue(strip.take(q))
        self.assertEqual((q.typed, q.keys), ("314159", [("ret",)]))
        self.assertEqual(out.getvalue().strip(), "strip: typed the code (6 digits)")
        self.assertNotIn("314159", out.getvalue())
        self.assertEqual(leaks.scan(out.getvalue(), "strip"), [])


if __name__ == "__main__":
    unittest.main()
