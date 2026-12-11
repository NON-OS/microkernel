# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The title render: tokens read from the crate, the mark from the kit file
as it is, no glow round it, grid lines at the token alphas, cards that
repeat to the byte and keep to the frame at every raster, a grade that
leaves every token where it was, and a stat card refused without a source."""

import hashlib
import io
import unittest

import numpy as np

from . import brand, kit, lut, plate, title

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
        self.assertTrue(b.font().is_file() and b.font(label=True).is_file())

    def test_the_curves_are_the_crate_curves(self):
        self.assertEqual([brand.ease("settle", t) for t in (0, 512, 1024)], [0, 896, 1024])
        self.assertEqual([brand.ease("leave", t) for t in (0, 512, 1024)], [0, 128, 1024])

    def test_the_mark_is_the_kit_file(self):
        self.assertTrue(kit.MARK.is_file())
        small, big = kit.raster(100), kit.raster(400)
        self.assertEqual((small.width, big.width), (100, 400))
        self.assertAlmostEqual(small.height / small.width, big.height / big.width, places=1)
        colours = {px[:3] for px in big.getdata() if px[3] == 255}
        self.assertIn(brand.load().color("cyan"), colours)

    def test_the_icon_is_the_bare_kit_zero(self):
        self.assertTrue(kit.ICON.is_file())
        icon = kit.raster(200, kit.ICON)
        self.assertEqual(icon.width, 200)
        # The bare zero is a line drawing: most of its box is clear.
        clear = sum(1 for px in icon.getdata() if px[3] == 0) / (icon.width * icon.height)
        self.assertGreater(clear, 0.4)

    def test_no_glow_round_the_mark(self):
        img = title.render(title.Card.of({"kind": "mark", "headline": "NØNOS"}), 960, 540).convert("RGB")
        a = np.asarray(img).astype(int)
        lit = np.argwhere(a.max(axis=2) > 0)
        top, left = lit.min(axis=0)
        # A band just outside the mark is the ground, not a halo.
        self.assertEqual(a[max(0, top - 12):top - 2, :].max(), 0)
        self.assertEqual(a[:, max(0, left - 12):left - 2].max(), 0)

    def test_the_grid_lines_are_the_tokens(self):
        img = plate.render(title.Card.of(CARD), 1920, 1080).convert("RGB")
        m = plate.GRID["margin_px"]
        col = (1920 - 2 * m) / plate.GRID["columns"]
        hair = img.getpixel((round(m + 5 * col), 300))
        self.assertEqual(hair, (round(255 * plate.GRID["hairline_alpha"]),) * 3)
        cross = img.getpixel((m - 3, m))
        self.assertEqual(cross, (round(255 * plate.GRID["mark_alpha"]),) * 3)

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
