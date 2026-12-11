# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The title render: tokens read from the crate, the Ø pixel for pixel as
the crate draws it (checked against BRAND_SHOTS when cargo is on PATH),
cards that repeat to the byte and keep to the frame at every raster, a
grade that leaves every token where it was, and a stat card refused
without a source."""

import hashlib
import io
import os
import shutil
import subprocess
import tempfile
import unittest

import numpy as np

from . import brand, lut, mark, plate, title

CARD = {"kind": "card", "label": "Chapter 03 / Tide", "headline": "A model on the metal",
        "line": "Qwen3 0.6B on CPU, inside its own capsule.", "top": ["NØNOS 0.9.4", "CH 03"],
        "telemetry": [["commit", "5a7e3c91d"]], "digest": "9d6e3428" * 8}


def png(img):
    b = io.BytesIO()
    img.save(b, "PNG")
    return hashlib.sha256(b.getvalue()).hexdigest()


class BrandTest(unittest.TestCase):
    def test_tokens_come_from_the_crate(self):
        b = brand.load()
        self.assertEqual(b.color("ground"), (0, 0, 0))
        self.assertEqual(b.color("cyan"), (0x66, 0xFF, 0xFF))
        self.assertEqual((b.text_family, b.label_family), ("Geist", "JetBrains Mono"))
        self.assertEqual(b.motion["CONFIRM_MS"], 400)
        self.assertEqual(b.mark["SLASH_FROM"], (912, 60))
        self.assertTrue(b.font().is_file() and b.font(label=True).is_file())

    def test_the_curves_are_the_crate_curves(self):
        self.assertEqual([brand.ease("settle", t) for t in (0, 512, 1024)], [0, 896, 1024])
        self.assertEqual([brand.ease("leave", t) for t in (0, 512, 1024)], [0, 128, 1024])

    def test_the_mark_is_symmetric_and_glows_outward(self):
        c = mark.coverage(96).astype(int)
        self.assertLessEqual(np.abs(c - c[::-1, ::-1]).max(), 24)
        g = mark.glow(96, 12, pad=12)
        self.assertEqual(g.shape, (120, 120))
        # Lit just outside the box (x 10 of the padded field), dark past its reach.
        self.assertGreater(int(g[60, 10]), 0)
        self.assertEqual(int(g[60, 0]), 0)

    @unittest.skipUnless(shutil.which("cargo"), "cargo is not on PATH")
    def test_the_mark_is_the_crate_mark(self):
        root = brand.ROOT / "nonos-brand-spec"
        with tempfile.TemporaryDirectory() as d:
            subprocess.run(["cargo", "test", "--release", "--quiet", "--test", "mark"], cwd=root, check=True,
                           capture_output=True, env={**os.environ, "BRAND_SHOTS": d})
            for s in (16, 32, 56, 96, 150, 432):
                data = open(f"{d}/mark_{s}.pgm", "rb").read()
                px = np.frombuffer(data[len(f"P5 {s} {s} 255\n"):], np.uint8).reshape(s, s)
                self.assertTrue((px == mark.coverage(s)).all(), s)

    def test_cards_repeat_to_the_byte(self):
        c = title.Card.of(CARD)
        self.assertEqual(png(plate.render(c, 960, 540)), png(plate.render(c, 960, 540)))
        self.assertEqual(png(title.render(c, 960, 540, t_ms=300)), png(title.render(c, 960, 540, t_ms=300)))

    def test_text_keeps_inside_the_frame_at_every_raster(self):
        c = title.Card.of(dict(CARD, kind="card"))
        for w, h in ((1920, 1080), (1080, 1920), (1080, 1080)):
            a = np.asarray(title.render(c, w, h).convert("L")).astype(int)
            lit = np.where(a.max(axis=0) > 128)[0]
            self.assertGreater(lit.min(), w * 0.05, (w, h))
            self.assertLess(lit.max(), w * 0.95, (w, h))

    def test_an_entrance_starts_clear_and_settles(self):
        c = title.Card.of(dict(CARD, kind="card"))
        first = np.asarray(title.render(c, 480, 270, t_ms=0).convert("L")).max()
        last = np.asarray(title.render(c, 480, 270, t_ms=2000).convert("L")).max()
        self.assertLess(first, 40)
        self.assertGreater(last, 200)

    def test_a_stat_card_needs_a_source(self):
        with self.assertRaises(ValueError):
            title.render(title.Card.of({"kind": "stat", "figure": "41"}), 480, 270)

    def test_the_grade_keeps_every_token(self):
        b = brand.load()
        t = np.array([b.color(k) for k in b.colors]) / 255
        for name in ("neutral", "film"):
            self.assertLessEqual(np.abs(lut.apply(t, name) - t).max() * 255, lut.TOKEN_TOLERANCE, name)
        self.assertEqual(lut.apply(np.zeros(3), "film").tolist(), [0, 0, 0])
        self.assertEqual(len(lut.cube("film").splitlines()), 4 + lut.N ** 3)


if __name__ == "__main__":
    unittest.main()
