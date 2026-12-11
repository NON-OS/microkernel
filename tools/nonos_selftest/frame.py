# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.

"""Whether a captured frame shows anything.

A frame is dark when one colour covers nearly all of it: the black screen a
boot showed when a service the desktop needs did not start, or a splash that
was never replaced by a solid fill. The desktop at any size shows a wallpaper,
a bar and text, so its most common colour covers far less."""

from . import png

# One colour over this share of the sampled pixels makes the frame dark.
UNIFORM = 0.98
# Every STEP-th pixel is sampled: 1920x1080 is then about 41,000 samples.
STEP = 50


def _token(data, i):
    """The next whitespace-separated header token from byte `i`, skipping
    comments, and the index just after it."""
    while i < len(data):
        if data[i:i + 1] == b"#":
            while i < len(data) and data[i:i + 1] not in (b"\n", b"\r"):
                i += 1
        elif data[i:i + 1].isspace():
            i += 1
        else:
            break
    j = i
    while j < len(data) and not data[j:j + 1].isspace():
        j += 1
    return data[i:j], j


def read_ppm(data):
    """(width, height, rgb bytes) of a binary PPM with 8-bit samples.
    Raises ValueError on anything else or on a short image."""
    magic, i = _token(data, 0)
    if magic != b"P6":
        raise ValueError("not a binary PPM")
    fields = []
    for _ in range(3):
        tok, i = _token(data, i)
        if not tok.isdigit():
            raise ValueError("bad PPM header")
        fields.append(int(tok))
    w, h, maxval = fields
    if w <= 0 or h <= 0 or maxval != 255:
        raise ValueError("unsupported PPM size or depth")
    pixels = data[i + 1:i + 1 + w * h * 3]
    if len(pixels) != w * h * 3:
        raise ValueError("PPM shorter than its header says")
    return w, h, pixels


def dominant_share(pixels, step=STEP):
    """The share of sampled pixels that have the most common colour."""
    counts = {}
    n = 0
    for off in range(0, len(pixels) - 2, 3 * step):
        key = pixels[off:off + 3]
        counts[key] = counts.get(key, 0) + 1
        n += 1
    return max(counts.values()) / n if n else 1.0


def read(data):
    """(width, height, rgb bytes) of a screendump, PNG or P6."""
    if data.startswith(png.SIGNATURE):
        return png.read_png(data)
    return read_ppm(data)


def dark(data):
    """Why the frame shows nothing, or None. `data` is the file of the screendump,
    PNG or P6."""
    w, h, pixels = read(data)
    share = dominant_share(pixels)
    if share < UNIFORM:
        return None
    r, g, b = pixels[0], pixels[1], pixels[2]
    return (f"the {w}x{h} frame is one colour (#{r:02x}{g:02x}{b:02x} over "
            f"{share:.1%} of it)")
