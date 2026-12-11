# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Plates: the engineering-plate style of the film titles. The layout grid
is drawn, not hidden: the margin frame and twelve columns as hairlines, a
registration cross at each corner, a telemetry row above the frame and a
readout block at the foot, all in JetBrains Mono. The headline is Geist
Medium, flush left on the first column. One line weight for every line, no
glow, no bloom, no particles; cyan only on the focus, the block behind the
chapter label. The mark is the kit file (kit.py).

GRID holds the shared grid tokens, read from nonos-brand-spec (grid.rs,
mod frame) in pixels at 1080 lines and scaled with the short side: the
loader, the website and the films read one copy.

Every readout is data from the take a plate stands over (commit, image
sha256, raster, frame, step), passed in by the edit from the manifest, never
typed into a film by hand. The bars at the foot right are the bits of the
image sha256, one bar per bit pair, with the digest printed under them: a
decal that says which image the film shows, not a scannable code."""

import contextlib
import re

from PIL import Image, ImageDraw

from . import kit, title
from .brand import SPEC
from .title import Painter, entrance, step_px

def frame_tokens():
    """The grid tokens from nonos-brand-spec (grid.rs, mod frame), the one
    source the loader, the website and the films read: lengths in pixels at
    1080 lines, opacities in percent."""
    text = (SPEC / "grid.rs").read_text(encoding="utf-8")
    body = text.split("pub mod frame")[1]
    c = {k: int(v) for k, v in re.findall(r"pub const ([A-Z_]+): u32 = (\d+);", body)}
    return {
        "columns": c["COLUMNS"],
        "margin_px": c["MARGIN"],
        "line_px": c["HAIRLINE"],
        "hairline_alpha": c["HAIRLINE_PERCENT"] / 100,
        "mark_px": c["MARK_ARM"],
        "mark_alpha": c["MARK_PERCENT"] / 100,
        "telemetry_px": c["TELEMETRY_PX"],
        "telemetry_alpha": c["TELEMETRY_PERCENT"] / 100,
        "telemetry_rise_px": c["TELEMETRY_RISE"],
        "baseline_px": c["BASELINE"],
    }


GRID = frame_tokens()


def bars(hexdigest, n=None):
    """Bar widths 1 to 4 from the bits of a hex digest, two bits a bar."""
    bits = bin(int(hexdigest, 16))[2:].zfill(len(hexdigest) * 4)
    widths = [int(bits[i:i + 2], 2) + 1 for i in range(0, len(bits), 2)]
    return widths[:n] if n else widths


class Plate(Painter):
    @contextlib.contextmanager
    def layer(self):
        """A clear layer to draw on, composited over the plate after: a
        drawn alpha blends, it does not replace the pixel under it."""
        over = Image.new("RGBA", self.img.size, (0, 0, 0, 0))
        yield ImageDraw.Draw(over)
        self.img = Image.alpha_composite(self.img, over)

    def px(self, key):
        """A GRID length in pixels of this frame (8 logical px per unit)."""
        return GRID[key] * self.u * 8 / 10

    def white(self, alpha):
        return (255, 255, 255, round(255 * alpha))

    def grid(self, alpha=1.0):
        """The margin frame, the column hairlines and the corner crosses."""
        w, h = self.w, self.h
        m, line = self.px("margin_px"), max(1, round(self.px("line_px")))
        hair = self.white(GRID["hairline_alpha"] * alpha)
        col = (w - 2 * m) / GRID["columns"]
        with self.layer() as d:
            d.rectangle([m, m, w - m, h - m], outline=hair, width=line)
            for i in range(1, GRID["columns"]):
                x = round(m + i * col)
                d.line([(x, m), (x, h - m)], fill=hair, width=line)
        k = self.px("mark_px") / 2
        cross = self.white(GRID["mark_alpha"] * alpha)
        with self.layer() as d:
            for cx, cy in ((m, m), (w - m, m), (m, h - m), (w - m, h - m)):
                d.line([(cx - k, cy), (cx + k, cy)], fill=cross, width=line)
                d.line([(cx, cy - k), (cx, cy + k)], fill=cross, width=line)
        return m, col

    def label_px(self):
        """The telemetry size in logical pixels, for Painter.text."""
        return GRID["telemetry_px"] * 8 / 10

    def chip(self, x, y, text, alpha=1.0):
        """The focus: `text` in ground colour on a solid cyan block."""
        px = self.label_px()
        f = self.font(px, label=True)
        track = self.b.tracking_milli / 1000 * px * self.u
        s = text.upper()
        tw = sum(f.getlength(c) for c in s) + track * max(0, len(s) - 1)
        pad, hgt = 12 * self.u, px * self.u * 2.2
        with self.layer() as d:
            d.rectangle([x, y, x + tw + 2 * pad, y + hgt], fill=self.b.color("cyan") + (round(255 * alpha),))
        self.text((x + pad, y + hgt / 2), s, px, "ground", label=True, alpha=alpha, anchor="lm")
        return y + hgt

    def barcode(self, x1, y1, hexdigest, height, alpha=1.0):
        """The digest bars, right edge at x1, bottom at y1, text-3 grey."""
        fill = self.b.color("text-3") + (round(255 * alpha),)
        unit = max(1, round(self.px("line_px") * 1.5))
        widths = bars(hexdigest, 48)
        total = sum(wd * unit + unit for wd in widths)
        x = x1 - total
        with self.layer() as d:
            for i, wd in enumerate(widths):
                if i % 2 == 0:
                    d.rectangle([x, y1 - height, x + wd * unit - 1, y1], fill=fill)
                x += wd * unit + unit
        return x1 - total


def render(card, width, height, t_ms=None, leave_at=None, brand=None):
    """A plate: card fields label, headline, line; extras `telemetry`
    (rows of [key, value]), `top` (the top row, a list of strings) and
    `digest` (the image sha256). A mark or stat card is the centred card
    of title.py laid on the same grid; a lower third has no grid."""
    if card.kind == "lower":
        return title.render(card, width, height, t_ms, leave_at, brand)
    p = Plate(width, height, brand)
    b, u = p.b, p.u
    a0, _ = entrance(t_ms, 0, b.motion, leave_at)
    if card.kind in ("mark", "stat"):
        p.img = title.render(card, width, height, t_ms, leave_at, brand)
        p.grid(a0)
        return p.img
    m, col = p.grid(a0)
    lab = p.label_px()
    x0 = m + 2 * p.px("baseline_px")
    top = card.extras.get("top", [])
    if top:
        p.text((m, m - p.px("telemetry_rise_px")), "  /  ".join(top), lab, "text", label=True,
               alpha=a0 * GRID["telemetry_alpha"], anchor="ls")
    p.mark(x0 + 18 * u, m + 2 * p.px("baseline_px") + 22 * u, 36 * u, a0)
    a, r = entrance(t_ms, 1, b.motion, leave_at)
    lift = 24 * u * r
    y = height * 0.40 + lift
    if card.label:
        y = p.chip(x0, y, card.label, a) + 3 * p.px("baseline_px")
    p.text((x0, y), card.headline, step_px(b, "title", 6), "text", alpha=a, anchor="la")
    a, r = entrance(t_ms, 2, b.motion, leave_at)
    if card.line:
        p.text((x0, y + 150 * u + 24 * u * r), card.line, step_px(b, "lead", 1), "text-2", "Regular",
               alpha=a, anchor="la")
    if card.extras.get("icon"):
        # The bare zero as the line drawing, across the last three columns.
        a, _ = entrance(t_ms, 1, b.motion, leave_at)
        p.mark(width - m - 1.5 * col, height * 0.42, 2.2 * col, a, kit.ICON)
    a, _ = entrance(t_ms, 3, b.motion, leave_at)
    rows = card.extras.get("telemetry", [])
    step = 2 * p.px("baseline_px") + lab * u
    yb = height - m - 2 * p.px("baseline_px") - len(rows) * step
    for k, v in rows:
        p.text((x0, yb), k, lab, "text", label=True, alpha=a * GRID["telemetry_alpha"], anchor="la")
        p.text((x0 + 2 * col, yb), v, lab, "text-2", label=True, alpha=a, anchor="la")
        yb += step
    digest = card.extras.get("digest")
    if digest:
        right = width - m - 2 * p.px("baseline_px")
        p.barcode(right, height - m - 6 * p.px("baseline_px"), digest, 5 * p.px("baseline_px"), a)
        p.text((right, height - m - 2 * p.px("baseline_px")), digest[:32], lab * 0.9, "text-3", label=True,
               alpha=a, anchor="rs")
    return p.img
