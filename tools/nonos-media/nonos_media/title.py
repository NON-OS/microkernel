# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Title cards from the brand alone: the ground, the official mark from the
kit file (kit.py, never redrawn), Geist Medium for display words and
JetBrains Mono for every label and every value; no glow, no bloom, one line
weight, and cyan only where the eye should go. Every colour a palette
token and every size a step of the type ramp. A card is one picture at any
frame size: its unit is the brand grid unit at 1080 lines (grid.rs gives 5
quarters there), scaled linearly with the short side, so the 4K card is the
1080 card at twice the pixels and the 9:16 and 1:1 cards keep their type.

Kinds: `card` (label, headline, line), `mark` (the mark, the word, a label),
`stat` (a figure from a run, its unit, a line and its source, which the
manifest must hold too), and `lower` (a label and a line over footage, on a
clear ground). With `t_ms` a card is drawn at that time of its entrance:
each part rises and fades in by the Settle curve over CONFIRM_MS, one
STEP_MS after the one before; the exit is the Leave curve over PANEL_MS."""

import re
from dataclasses import dataclass, field

from PIL import Image, ImageDraw, ImageFont

from . import kit
from .brand import SPEC, ease, load

KINDS = ("card", "mark", "stat", "lower")
# The widest a line of text may run, as a share of the frame width.
MEASURE = 0.86


def film_unit(width, height):
    """Pixels per brand grid unit on a film frame: the 1080 line unit,
    UNIT * quarters / 4, times short side / 1080."""
    text = (SPEC / "grid.rs").read_text(encoding="utf-8")
    unit = int(re.search(r"pub const UNIT: u32 = (\d+);", text).group(1))
    quarters = int(re.search(r"s if s >= 1000 => (\d+)", text).group(1))
    return unit * quarters / 4 * min(width, height) / 1080


def step_px(brand, step, up=0):
    """A type ramp step in logical pixels, `up` steps of RATIO above it."""
    return brand.sizes[step] * (brand.ratio_milli / 1000) ** up


@dataclass
class Card:
    kind: str
    label: str = ""
    headline: str = ""
    line: str = ""
    figure: str = ""
    unit: str = ""
    source: str = ""
    extras: dict = field(default_factory=dict)

    @staticmethod
    def of(d):
        d = dict(d)
        kind = d.pop("kind")
        if kind not in KINDS:
            raise ValueError(f"title: unknown card kind {kind!r}")
        known = {k: d.pop(k) for k in list(d) if k in Card.__dataclass_fields__}
        return Card(kind=kind, extras=d, **known)


class Painter:
    def __init__(self, width, height, brand=None, clear=False):
        self.b = brand or load()
        self.w, self.h = width, height
        self.u = film_unit(width, height) / 8  # pixels per logical pixel
        ground = (0, 0, 0, 0) if clear else self.b.color("ground") + (255,)
        self.img = Image.new("RGBA", (width, height), ground)

    def font(self, px, weight="Medium", label=False):
        return ImageFont.truetype(str(self.b.font(weight, label)), max(1, round(px * self.u)))

    def text(self, xy, s, px, token, weight="Medium", label=False, alpha=1.0, anchor="ma", mono=False):
        """`s` at xy; a label is upper case and tracked by the brand; a
        value (`mono`) is in the label face as written."""
        f = self.font(px, weight, label or mono)
        while not label and px > 4 and f.getlength(s) > self.w * MEASURE:
            px *= 0.96
            f = self.font(px, weight, label)
        rgba = self.b.color(token) + (round(255 * alpha),)
        layer = Image.new("RGBA", self.img.size, (0, 0, 0, 0))
        d = ImageDraw.Draw(layer)
        if label:
            s = s.upper()
            track = self.b.tracking_milli / 1000 * px * self.u
            widths = [d.textlength(c, font=f) for c in s]
            total = sum(widths) + track * max(0, len(s) - 1)
            x = xy[0] - {"m": total / 2, "r": total}.get(anchor[0], 0)
            for c, cw in zip(s, widths):
                d.text((x, xy[1]), c, font=f, fill=rgba, anchor="l" + anchor[1])
                x += cw + track
        else:
            d.text(xy, s, font=f, fill=rgba, anchor=anchor)
        self.img = Image.alpha_composite(self.img, layer)

    def mark(self, cx, cy, size, alpha=1.0, path=kit.MARK):
        """A kit mark centred at (cx, cy), `size` pixels wide: the tile,
        or with path=kit.ICON the bare zero."""
        self.img = kit.place(self.img, cx, cy, size, alpha, path)


def entrance(t_ms, i, motion, leave_at=None):
    """(alpha, rise 0..1) of part `i` at t_ms of the card life."""
    if t_ms is None:
        return 1.0, 0.0
    start = i * motion["STEP_MS"]
    p = ease("settle", (t_ms - start) * 1024 // motion["CONFIRM_MS"]) / 1024
    if leave_at is not None and t_ms >= leave_at:
        p *= 1 - ease("leave", (t_ms - leave_at) * 1024 // motion["PANEL_MS"]) / 1024
    return p, 1 - p


def render(card, width, height, t_ms=None, leave_at=None, brand=None):
    """The card as an RGBA image width x height, at t_ms of its entrance."""
    p = Painter(width, height, brand, clear=card.kind == "lower")
    b, u, cx, cy = p.b, p.u, width / 2, height / 2
    lift = lambda r: 24 * u * r

    def part(i):
        return entrance(t_ms, i, b.motion, leave_at)

    if card.kind == "mark":
        a, r = part(0)
        p.mark(cx, cy - 60 * u + lift(r), 200 * u, a)
        a, r = part(1)
        if card.headline:
            p.text((cx, cy + 110 * u + lift(r)), card.headline, step_px(b, "title", 2), "text", alpha=a)
        a, r = part(2)
        if card.label:
            p.text((cx, cy + 190 * u + lift(r)), card.label, b.sizes["label"] * 1.5, "text-2", label=True, alpha=a)
    elif card.kind == "card":
        cy += 40 * u
        a, r = part(0)
        p.mark(cx, cy - 150 * u + lift(r), 64 * u, a)
        if card.label:
            p.text((cx, cy - 90 * u + lift(r)), card.label, b.sizes["label"] * 1.5, "text-2", label=True, alpha=a)
        a, r = part(1)
        p.text((cx, cy - 50 * u + lift(r)), card.headline, step_px(b, "title", 3), "text", alpha=a)
        a, r = part(2)
        if card.line:
            p.text((cx, cy + 50 * u + lift(r)), card.line, step_px(b, "lead", 1), "text-2", "Regular", alpha=a)
    elif card.kind == "stat":
        if not card.source:
            raise ValueError("title: a stat card names its source (commit, image, command)")
        a, r = part(0)
        p.text((cx, cy - 130 * u + lift(r)), card.label, b.sizes["label"] * 1.5, "text-2", label=True, alpha=a)
        a, r = part(1)
        p.text((cx, cy - 90 * u + lift(r)), card.figure + (" " + card.unit if card.unit else ""),
               step_px(b, "title", 5), "text", alpha=a, mono=True)
        a, r = part(2)
        p.text((cx, cy + 50 * u + lift(r)), card.line, step_px(b, "lead", 1), "text-2", "Regular", alpha=a)
        p.text((cx, cy + 120 * u + lift(r)), card.source, b.sizes["label"] * 1.5, "text-3", label=True, alpha=a)
    else:
        a, r = part(0)
        x, y = 96 * u, height - 200 * u + lift(r)
        p.text((x, y), card.label, b.sizes["label"] * 1.5, "text-2", label=True, alpha=a, anchor="la")
        p.text((x, y + 34 * u), card.headline, step_px(b, "title", 1), "text", alpha=a, anchor="la")
    return p.img
