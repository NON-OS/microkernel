# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The primary button found and clicked: a dialog drawn as the toolkit
draws one (ground, a raised card, a Primary button with a label, a
Secondary button beside it) at 1920x1080 and 3840x2160 gives the exact
centre; a screen with no primary button, and one with two of the same
size, are refused; the parsed fill is the Ink accent; and the click is an
absolute move scaled to the screendump, then press and release."""

import contextlib
import io
import sys
import tempfile
import unittest
from pathlib import Path

import numpy as np
from PIL import Image

from . import button

sys.path.insert(0, str(button.ROOT / "tools"))
sys.path.insert(0, str(button.ROOT / "userland/capsule_install/e2e"))

GROUND, CARD, RAISED, EDGE = (0x0A, 0x0B, 0x0D), (0x10, 0x12, 0x15), (0x16, 0x18, 0x1B), (0x62, 0x64, 0x6A)
TEXT, ON_ACCENT, BLEND = (0xF2, 0xF3, 0xF7), (0x0A, 0x0B, 0x0D), (0x38, 0x85, 0x86)
ACCENT = (0x66, 0xFF, 0xFF)


def rounded(img, x, y, w, h, r, colour):
    yy, xx = np.mgrid[0:h, 0:w]
    cx = np.clip(xx, r, w - 1 - r)
    cy = np.clip(yy, r, h - 1 - r)
    inside = (xx - cx) ** 2 + (yy - cy) ** 2 <= r * r
    img[y:y + h, x:x + w][inside] = colour


def label(img, x, y, w, h, s, ink):
    """A word of blocky letters with soft edges in the middle of a body."""
    lw, lh = 10 * s * 4, 12 * s
    lx, ly = x + (w - lw) // 2, y + (h - lh) // 2
    for i in range(4):
        gx = lx + i * 10 * s
        img[ly:ly + lh, gx:gx + 7 * s] = BLEND
        img[ly + s:ly + lh - s, gx + s:gx + 6 * s] = ink


def body(img, x, y, w, h, s, fill, ink, edge=None):
    rounded(img, x, y, w, h, 8 * s, edge or fill)
    if edge:
        rounded(img, x + s, y + s, w - 2 * s, h - 2 * s, 7 * s, fill)
    label(img, x, y, w, h, s, ink)


def dialog(s, path, primary=1):
    """A prompt at scale `s` with `primary` Primary buttons of one size;
    the box (x, y, w, h) of each."""
    W, H = 1920 * s, 1080 * s
    img = np.empty((H, W, 3), np.uint8)
    img[:] = GROUND
    img[40 * s:80 * s, 0:300 * s] = ACCENT
    cx, cy, cw, ch = 660 * s, 380 * s, 600 * s, 300 * s
    rounded(img, cx, cy, cw, ch, 12 * s, CARD)
    label(img, cx + 24 * s, cy + 24 * s, 200 * s, 30 * s, s, TEXT)
    bw, bh, by = 120 * s, 36 * s, cy + ch - 60 * s
    body(img, cx + cw - 24 * s - 2 * bw - 12 * s, by, bw, bh, s, RAISED, TEXT, EDGE)
    boxes = []
    for i in range(primary):
        bx = cx + cw - 24 * s - bw - i * (2 * bw + 24 * s) - (bw + 12 * s if i else 0)
        body(img, bx, by, bw, bh, s, ACCENT, ON_ACCENT)
        boxes.append((bx, by, bw, bh))
    Image.fromarray(img).save(path)
    return boxes


class Pointer:
    def __init__(self, png):
        self.png, self.events = png, []

    def shot(self, path):
        Path(path).write_bytes(Path(self.png).read_bytes())

    def cmd(self, name, **args):
        self.events.append((name, args["events"]))
        return {"return": {}}


class ButtonTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.png = Path(self.tmp.name) / "screen.png"

    def tearDown(self):
        self.tmp.cleanup()

    def test_the_fill_parse_is_the_ink_accent(self):
        self.assertEqual(button.primary(), 0x66FFFF)
        self.assertEqual(button.heights(), (36, 288))

    def test_the_centre_is_exact_at_both_sizes(self):
        for s in (1, 2):
            with self.subTest(s=s):
                (x, y, w, h), = dialog(s, self.png)
                self.assertEqual(button.find(self.png), ((x + w // 2, y + h // 2), (1920 * s, 1080 * s)))

    def test_no_primary_button_is_refused(self):
        dialog(1, self.png, primary=0)
        with self.assertRaisesRegex(ValueError, "no primary button"):
            button.find(self.png)

    def test_a_filled_box_without_a_label_is_no_button(self):
        img = np.zeros((1080, 1920, 3), np.uint8)
        rounded(img, 100, 100, 120, 36, 8, ACCENT)
        Image.fromarray(img).save(self.png)
        with self.assertRaisesRegex(ValueError, "no primary button"):
            button.find(self.png)

    def test_two_equal_buttons_are_refused(self):
        dialog(2, self.png, primary=2)
        with self.assertRaisesRegex(ValueError, "two of the same size"):
            button.find(self.png)

    def test_only_the_primary_kind_is_taken(self):
        dialog(1, self.png)
        with self.assertRaisesRegex(ValueError, "no button kind"):
            button.take(Pointer(self.png), "secondary")

    def test_the_click_is_an_absolute_move_then_press_and_release(self):
        (x, y, w, h), = dialog(2, self.png)
        q, out = Pointer(self.png), io.StringIO()
        with contextlib.redirect_stdout(out):
            self.assertTrue(button.take(q))
        cx, cy = x + w // 2, y + h // 2
        scale = lambda v, n: v * 0x7FFF // (n - 1)
        self.assertEqual(q.events, [
            ("input-send-event", [{"type": "abs", "data": {"axis": "x", "value": scale(cx, 3840)}},
                                  {"type": "abs", "data": {"axis": "y", "value": scale(cy, 2160)}}]),
            ("input-send-event", [{"type": "btn", "data": {"down": True, "button": "left"}}]),
            ("input-send-event", [{"type": "btn", "data": {"down": False, "button": "left"}}]),
        ])
        self.assertEqual(out.getvalue().strip(), f"button: clicked the primary button at {cx},{cy}")


if __name__ == "__main__":
    unittest.main()
