# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The primary button of the prompt on screen, found in a screendump and
clicked, for prompts a person approves only with the pointer (the trust
prompt for a developer key, the launch consent prompts).

A Primary button is filled with the accent of the theme (the toolkit
button/look.rs), and the theme a process paints with first is SCHEMES[0]
(theme/schemes/table.rs), the NONOS Ink scheme, whose accent is written
once in design/roles_set.rs. The fill is parsed along that chain from the
Rust source, so the colour cannot drift; any link that no longer reads as
expected is refused. The plausible heights follow CONTROL_H and the scale
range (design/size.rs, design/scale.rs) the same way.

A region of that exact colour is a button when its edges run straight
between rounded corners, it is wider than tall, its height is a control
height at some scale, and its middle holds a label in another colour. The
largest such region is clicked at its centre; none, or two of the same
size, fails the run."""

import re
import tempfile
import time
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
KIT = ROOT / "userland/toolkit/src"


def read(path):
    return (KIT / path).read_text(encoding="utf-8")


def found(pattern, text, what):
    m = re.search(pattern, text, re.S)
    if not m:
        raise ValueError(f"button: {what} no longer reads as expected")
    return m


def primary():
    """The fill of a Primary button in the first theme, as 0xRRGGBB."""
    found(r"Kind::Primary\s*=>\s*look\(Some\(r\.accent\)", read("widgets/button/look.rs"),
          "the Primary fill in button/look.rs")
    found(r"pub const SCHEMES: \[Scheme; \d+\] = \[\s*nonos::INK,", read("theme/schemes/table.rs"),
          "the first scheme in schemes/table.rs")
    found(r"pub const INK: Scheme = seeds\(&roles::INK\);.*accent: r\.accent,", read("theme/schemes/nonos.rs"),
          "the Ink scheme in schemes/nonos.rs")
    m = found(r"pub const INK: Roles = Roles \{[^}]*?\baccent: 0x([0-9A-Fa-f]{4})_([0-9A-Fa-f]{4}),",
              read("design/roles_set.rs"), "the Ink accent in design/roles_set.rs")
    argb = int(m.group(1) + m.group(2), 16)
    if argb >> 24 != 0xFF:
        raise ValueError("button: the Ink accent is not opaque")
    return argb & 0xFFFFFF


def heights():
    """The plausible button heights: CONTROL_H at the smallest scale, to
    twice CONTROL_H at the largest (a label drawn taller than the control)."""
    h = int(found(r"pub const CONTROL_H: u32 = (\d+);", read("design/size.rs"), "CONTROL_H").group(1))
    scale = read("design/scale.rs")
    lo = int(found(r"const MIN_QUARTERS: u32 = (\d+);", scale, "MIN_QUARTERS").group(1))
    hi = int(found(r"const MAX_QUARTERS: u32 = (\d+);", scale, "MAX_QUARTERS").group(1))
    return h * lo // 4, 2 * h * hi // 4


def regions(mask):
    """The 4-connected regions of `mask`, each a list of (row, start, end)
    runs, by joining the runs of each row to those they touch above."""
    parent = []

    def root(i):
        while parent[i] != i:
            parent[i] = parent[parent[i]]
            i = parent[i]
        return i

    runs, above = [], []
    for y, row in enumerate(mask):
        edges = np.flatnonzero(np.diff(np.concatenate(([0], row.view(np.int8), [0]))))
        here = []
        for a, b in zip(edges[::2], edges[1::2]):
            i = len(runs)
            runs.append((y, int(a), int(b)))
            parent.append(i)
            for j, (_, c, d) in above:
                if c < b and a < d:
                    parent[root(j)] = root(i)
            here.append((i, (y, int(a), int(b))))
        above = here
    groups = {}
    for i, r in enumerate(runs):
        groups.setdefault(root(i), []).append(r)
    return list(groups.values())


def shaped(runs, mask, tall):
    """The box (x, y, w, h) of a region shaped like a button with a label,
    or None."""
    y0, y1 = runs[0][0], runs[-1][0] + 1
    x0, x1 = min(r[1] for r in runs), max(r[2] for r in runs)
    w, h = x1 - x0, y1 - y0
    if not (tall[0] <= h <= tall[1] and w > h):
        return None
    inset = -(-h // 4)
    box = np.zeros((h, w), bool)
    for y, a, b in runs:
        box[y - y0, a - x0:b - x0] = True
    edges = (box[0, inset:w - inset], box[-1, inset:w - inset], box[inset:h - inset, 0], box[inset:h - inset, -1])
    if not all(e.all() for e in edges):
        return None
    if box[inset:h - inset, inset:w - inset].all():
        return None
    return x0, y0, w, h


def find(png, colour=None):
    """The centre (x, y) of the primary button in `png` and the picture size."""
    colour = primary() if colour is None else colour
    img = np.asarray(Image.open(png).convert("RGB"))
    want = np.array([(colour >> 16) & 0xFF, (colour >> 8) & 0xFF, colour & 0xFF], np.uint8)
    mask = (img == want).all(axis=2)
    tall = heights()
    boxes = [b for b in (shaped(r, mask, tall) for r in regions(mask)) if b]
    if not boxes:
        raise ValueError(f"button: no primary button (fill #{colour:06X}) on screen")
    boxes.sort(key=lambda b: b[2] * b[3], reverse=True)
    if len(boxes) > 1 and boxes[0][2] * boxes[0][3] == boxes[1][2] * boxes[1][3]:
        raise ValueError(f"button: {len(boxes)} primary buttons on screen, two of the same size")
    x, y, w, h = boxes[0]
    return (x + w // 2, y + h // 2), (img.shape[1], img.shape[0])


def take(q, arg=""):
    """Screendump the guest, find the primary button and click its centre."""
    from nonos_drive.step import absolute, click
    if arg not in ("", "primary"):
        raise ValueError(f"button: no button kind {arg!r}; only the primary button is found exactly")
    with tempfile.TemporaryDirectory(prefix="button-") as d:
        png = Path(d) / "button.png"
        q.shot(str(png))
        (x, y), (w, h) = find(png)
    absolute(q, x, y, w, h)
    time.sleep(0.1)
    click(q)
    print(f"  button: clicked the primary button at {x},{y}", flush=True)
    return True
