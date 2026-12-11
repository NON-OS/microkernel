# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The official mark, from the brand kit files and nowhere else. An SVG is
rasterised as it is, by librsvg through ffmpeg, at the width a card asks
for; its geometry and colour are never redrawn or changed here.

Two files, by role: MARK, the filled tile, is the brand mark (title cards,
the end card, the corner bug); ICON, the bare stroked zero, is the line
drawing form inside plates and diagrams, the stroke the boot ledger fills."""

import functools
import io
import subprocess

from PIL import Image

from .brand import ROOT

MARK = ROOT / "nonos-bootloader/assets/brand/nonos-mark-cyan.svg"
ICON = ROOT / "nonos-bootloader/assets/brand/nonos-icon-cyan.svg"


@functools.lru_cache(maxsize=64)
def raster(width, path=MARK):
    """The kit SVG at `width` pixels wide, aspect kept, as RGBA."""
    out = subprocess.run(["ffmpeg", "-v", "error", "-width", str(int(width)), "-i", str(path),
                          "-frames:v", "1", "-f", "image2pipe", "-c:v", "png", "-"],
                         capture_output=True, check=True).stdout
    return Image.open(io.BytesIO(out)).convert("RGBA")


def place(img, cx, cy, width, alpha=1.0, path=MARK):
    """The mark centred at (cx, cy) on `img`, `width` pixels wide."""
    m = raster(max(8, round(width)), path)
    if alpha < 1.0:
        a = m.getchannel("A").point(lambda v: round(v * alpha))
        m = m.copy()
        m.putalpha(a)
    layer = Image.new("RGBA", img.size, (0, 0, 0, 0))
    layer.alpha_composite(m, (round(cx - m.width / 2), round(cy - m.height / 2)))
    return Image.alpha_composite(img, layer)
