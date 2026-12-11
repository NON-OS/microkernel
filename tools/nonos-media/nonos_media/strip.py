# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The code on the kernel consent strip, read from a screendump like a
person reads it, and typed back.

The strip (src/security/workbench/strip.rs) is a band of BACK across the
bottom of the screen; its code is drawn in CODE with the kernel bitmap font
at the console scale. The digit glyphs are parsed from the kernel font
source (num.rs) and the count from answer.rs (DIGITS), so the reader
follows the kernel with no copy to drift. A glyph cell is 8 font columns
wide; the scale is the height of the code over the rows the digits span.
Every cell must match one digit exactly, or the read is refused.

The code is a consent secret: it is never printed, logged or kept on disk
(the screendump lives in a temporary folder removed at once)."""

import re
import tempfile
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
FONT = ROOT / "src/sys/boot_log/font/num.rs"
ANSWER = ROOT / "src/security/workbench/rule/answer.rs"
BACK = (0x10, 0x18, 0x30)
CODE = (0xFF, 0xFF, 0xFF)
WIDE = 8


def digits(source=FONT):
    """The digit glyphs of the kernel font: digit -> 16 rows of 8 bits."""
    text = Path(source).read_text(encoding="utf-8")
    found = {d: [int(v, 0) for v in rows.split(",")]
             for d, rows in re.findall(r"b'(\d)'\s*=>\s*\[([^\]]*)\]", text)}
    if sorted(found) != list("0123456789") or any(len(r) != 16 for r in found.values()):
        raise ValueError(f"strip: the digit glyphs in {source} are not ten rows of 16")
    return {d: np.array([[(r >> (7 - c)) & 1 for c in range(WIDE)] for r in rows], bool)
            for d, rows in found.items()}


def count(source=ANSWER):
    """How many digits a code has: DIGITS in answer.rs."""
    m = re.search(r"pub const DIGITS: u8 = (\d+);", Path(source).read_text(encoding="utf-8"))
    if not m:
        raise ValueError(f"strip: no DIGITS in {source}")
    return int(m.group(1))


def band(img):
    """The rows of the band: the run at the bottom where BACK holds most of
    each row."""
    back = (img == BACK).all(axis=2).mean(axis=1) >= 0.5
    if not back[-1]:
        raise ValueError("strip: no consent band at the bottom of the screen")
    top = len(back) - int(np.argmin(back[::-1])) if not back.all() else 0
    return img[top:]


def scale(on, font):
    """The scale the code is drawn at: the height of its first glyph over
    the rows the digit glyphs span."""
    cols = np.nonzero(on.any(axis=0))[0]
    run = cols[:int(np.argmax(np.diff(np.append(cols, cols[-1] + 2)) > 1)) + 1]
    ys = np.nonzero(on[:, run].any(axis=1))[0]
    lit = [r for r in range(16) if any(g[r].any() for g in font.values())]
    span, tall = lit[-1] - lit[0] + 1, ys[-1] - ys[0] + 1
    if tall % span:
        raise ValueError(f"strip: the code is {tall} rows tall, no whole scale of the font")
    return tall // span, ys[0] - lit[0] * (tall // span)


def first_group(on, s):
    """The code ink alone: the first run of ink with no gap of a whole cell,
    so the marks of what has been typed, further on, are left out."""
    cols = np.nonzero(on.any(axis=0))[0]
    gaps = np.nonzero(np.diff(cols) > WIDE * s)[0]
    end = cols[gaps[0]] + 1 if len(gaps) else cols[-1] + 1
    return on[:, cols[0]:end]


def glyph(cell, s):
    """The font bitmap of one cell, or None when a block is not whole."""
    blocks = cell.reshape(16, s, WIDE, s)
    full, none = blocks.all(axis=(1, 3)), ~blocks.any(axis=(1, 3))
    return full if (full | none).all() else None


def reading(ink, s, shift, font):
    """The digits the ink reads with its first cell `shift` blocks left of
    the ink, or None when a cell is no digit."""
    n = -(-(ink.shape[1] + shift * s) // (WIDE * s))
    grid = np.zeros((16 * s, n * WIDE * s), bool)
    grid[:ink.shape[0], shift * s:shift * s + ink.shape[1]] = ink
    out = ""
    for i in range(n):
        g = glyph(grid[:, i * WIDE * s:(i + 1) * WIDE * s], s)
        d = next((d for d, f in font.items() if g is not None and (f == g).all()), None)
        if d is None:
            return None
        out += d
    return out


def read(png, font=None, want=None):
    """The code on the strip in `png`, refused unless exact."""
    font = font or digits()
    want = count() if want is None else want
    on = (band(np.asarray(Image.open(png).convert("RGB"))) == CODE).all(axis=2)
    if not on.any():
        raise ValueError("strip: the band holds no code")
    s, top = scale(on, font)
    ink = first_group(on, s)
    if top < 0 or ink[top:top + 16 * s].sum() != ink.sum():
        raise ValueError("strip: the code does not sit in one line of the band")
    ink = ink[top:top + 16 * s]
    found = {r for r in (reading(ink, s, k, font) for k in range(WIDE)) if r is not None}
    if not found:
        raise ValueError("strip: a glyph of the code matches no digit of the kernel font")
    if len(found) > 1:
        raise ValueError(f"strip: the code reads {len(found)} ways")
    code = found.pop()
    if len(code) != want:
        raise ValueError(f"strip: the code has {len(code)} digits, not {want}")
    return code


def take(q):
    """Screendump the guest, read the code and type it with Enter."""
    from nonos_drive.step import sent
    with tempfile.TemporaryDirectory(prefix="strip-") as d:
        png = Path(d) / "strip.png"
        q.shot(str(png))
        code = read(png)
    try:
        q.type_text(code)
    except RuntimeError:
        raise RuntimeError("strip: QEMU refused a key of the code") from None
    if not sent(q.key("ret"), "ret"):
        raise RuntimeError("strip: QEMU refused Enter after the code")
    print(f"  strip: typed the code ({len(code)} digits)", flush=True)
    return True
