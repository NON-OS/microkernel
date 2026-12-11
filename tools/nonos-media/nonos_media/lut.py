# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The grade, as 3D LUTs written by code (.cube, 33 points a side).

The footage is the screen of a real machine, so the grade may not change
what the screen says. `neutral` is the identity. `film` is a soft S-curve
on luma, mixed in at a fifth, with black held at black (the brand ground
is pure black and stays so) and white at white; hue is never turned, and
every palette token lands within TOKEN_TOLERANCE of itself (the test holds
that), so cyan is still cyan and an amber check is still amber."""

from pathlib import Path

import numpy as np

N = 33
STRENGTH = 0.2
TOKEN_TOLERANCE = 12  # out of 255, per channel


def curve(x):
    """The S-curve: smoothstep, pinned at 0 and 1."""
    return x * x * (3 - 2 * x)


def apply(rgb, name):
    """The grade on an array of RGB in 0..1, shape (..., 3)."""
    rgb = np.asarray(rgb, dtype=np.float64)
    if name == "neutral":
        return rgb
    if name != "film":
        raise ValueError(f"lut: unknown grade {name!r}")
    y = rgb @ np.array([0.2126, 0.7152, 0.0722])
    y2 = y + (curve(y) - y) * STRENGTH
    scale = np.where(y > 1e-6, y2 / np.maximum(y, 1e-6), 1.0)[..., None]
    return np.clip(rgb * scale, 0, 1)


def cube(name):
    """The .cube text of a grade: red varies fastest, as the format reads."""
    g = np.linspace(0, 1, N)
    b, gg, r = np.meshgrid(g, g, g, indexing="ij")
    rgb = np.stack([r, gg, b], axis=-1).reshape(-1, 3)
    out = apply(rgb, name)
    lines = [f'TITLE "nonos-{name}"', f"LUT_3D_SIZE {N}", "DOMAIN_MIN 0 0 0", "DOMAIN_MAX 1 1 1"]
    lines += [f"{v[0]:.6f} {v[1]:.6f} {v[2]:.6f}" for v in out]
    return "\n".join(lines) + "\n"


def path(name, cache):
    """The .cube file of a grade, written once; None for neutral, which
    the edit skips rather than run through an identity LUT."""
    if name == "neutral":
        return None
    p = Path(cache) / f"grade-{name}.cube"
    text = cube(name)
    if not p.exists() or p.read_text() != text:
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text)
    return p
