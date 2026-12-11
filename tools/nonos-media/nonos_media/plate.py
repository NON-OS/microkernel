# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Plates: the grid style of the film titles. The layout grid is drawn, not
hidden: twelve columns and the outer frame in the rule token, registration
marks at the corners, a telemetry row across the top and a readout block at
the foot, all in the label face, upper case and tracked. The headline is
Geist, flush left on the first column. One accent and only one: a solid
block behind the chapter label, with ground-coloured text on it.

Every readout is data from the take a plate stands over (commit, image
sha256, raster, frame, step), passed in by the edit from the manifest,
never typed into a film by hand. The bars at the foot right are the bits
of the image sha256, one bar per bit pair, with the digest printed under
them: a decal that says which image the film shows. They are not a
scannable barcode and are not described as one.

The accent is a palette token (`accent`, default cyan). The brand has no
yellow or orange token beside `warn`, which means a missing check on every
NØNOS screen; using it for decoration is a brand decision, not a film one."""

import numpy as np
from PIL import ImageDraw

from .title import Painter, entrance, step_px

COLUMNS = 12


def bars(hexdigest, n=None):
    """Bar widths 1 to 4 from the bits of a hex digest, two bits a bar."""
    bits = bin(int(hexdigest, 16))[2:].zfill(len(hexdigest) * 4)
    widths = [int(bits[i:i + 2], 2) + 1 for i in range(0, len(bits), 2)]
    return widths[:n] if n else widths


class Plate(Painter):
    def grid(self, alpha=1.0):
        """The frame, the columns and the corner marks."""
        u, w, h = self.u, self.w, self.h
        m = 48 * u
        d = ImageDraw.Draw(self.img, "RGBA")
        rule = self.b.color("rule") + (round(255 * alpha),)
        mark = self.b.color("text-3") + (round(255 * alpha),)
        line = max(1, round(u))
        d.rectangle([m, m, w - m, h - m], outline=rule, width=line)
        col = (w - 2 * m) / COLUMNS
        for i in range(1, COLUMNS):
            x = round(m + i * col)
            d.line([(x, m), (x, h - m)], fill=rule, width=line)
        k = 16 * u
        for cx, cy in ((m, m), (w - m, m), (m, h - m), (w - m, h - m)):
            d.line([(cx - k, cy), (cx + k, cy)], fill=mark, width=line)
            d.line([(cx, cy - k), (cx, cy + k)], fill=mark, width=line)
        return m, col

    def chip(self, x, y, text, accent, alpha=1.0):
        """`text` in ground colour on a solid accent block, left at x."""
        px = self.b.sizes["label"] * 1.5
        f = self.font(px, label=True)
        track = self.b.tracking_milli / 1000 * px * self.u
        s = text.upper()
        tw = sum(f.getlength(c) for c in s) + track * max(0, len(s) - 1)
        pad, hgt = 12 * self.u, px * self.u * 1.9
        d = ImageDraw.Draw(self.img, "RGBA")
        d.rectangle([x, y, x + tw + 2 * pad, y + hgt], fill=self.b.color(accent) + (round(255 * alpha),))
        self.text((x + pad, y + hgt / 2), s, px, "ground", label=True, alpha=alpha, anchor="lm")
        return y + hgt

    def barcode(self, x1, y1, hexdigest, height, alpha=1.0):
        """The digest bars, right edge at x1, bottom at y1."""
        d = ImageDraw.Draw(self.img, "RGBA")
        fill = self.b.color("text") + (round(255 * alpha),)
        unit = max(1, round(1.5 * self.u))
        widths = bars(hexdigest, 48)
        total = sum(wd * unit + unit for wd in widths)
        x = x1 - total
        for i, wd in enumerate(widths):
            if i % 2 == 0:
                d.rectangle([x, y1 - height, x + wd * unit - 1, y1], fill=fill)
            x += wd * unit + unit
        return x1 - total


def render(card, width, height, t_ms=None, leave_at=None, brand=None, accent="cyan"):
    """A plate: card fields label, headline, line; extras `telemetry`
    (rows of [key, value]), `top` (the top row, a list of strings) and
    `digest` (the image sha256)."""
    p = Plate(width, height, brand)
    b, u = p.b, p.u
    a0, _ = entrance(t_ms, 0, b.motion, leave_at)
    m, col = p.grid(a0)
    lab = b.sizes["label"] * 1.2
    x0 = m + 16 * u
    top = card.extras.get("top", [])
    if top:
        p.text((x0, m - 18 * u), "  /  ".join(top), lab, "text-3", label=True, alpha=a0, anchor="ls")
    p.mark(x0 + 20 * u, m + 36 * u, 40 * u, a0, glow=False)
    a, r = entrance(t_ms, 1, b.motion, leave_at)
    lift = 24 * u * r
    y = height * 0.40 + lift
    if card.label:
        y = p.chip(x0, y, card.label, accent, a) + 24 * u
    p.text((x0, y), card.headline, step_px(b, "title", 6), "text", alpha=a, anchor="la")
    a, r = entrance(t_ms, 2, b.motion, leave_at)
    if card.line:
        p.text((x0, y + 150 * u + 24 * u * r), card.line, step_px(b, "lead", 1), "text-2", "Regular",
               alpha=a, anchor="la")
    a, _ = entrance(t_ms, 3, b.motion, leave_at)
    rows = card.extras.get("telemetry", [])
    yb = height - m - 24 * u - len(rows) * lab * u * 1.9
    for k, v in rows:
        p.text((x0, yb), k, lab, "text-3", label=True, alpha=a, anchor="la")
        p.text((x0 + 2 * col, yb), v, lab, "text-2", label=True, alpha=a, anchor="la")
        yb += lab * u * 1.9
    digest = card.extras.get("digest")
    if digest:
        right = width - m - 16 * u
        p.barcode(right, height - m - 48 * u, digest, 56 * u, a)
        p.text((right, height - m - 22 * u), digest[:32], lab * 0.9, "text-3", label=True, alpha=a, anchor="rs")
    return p.img


def flat(img):
    """An RGBA plate as an RGB array, for an encoder."""
    return np.asarray(img.convert("RGB"))
