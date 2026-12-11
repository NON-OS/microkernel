# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The Ø at any size, as nonos-brand-spec draws it (mark.rs and
mark_geometry.rs): the same fixed-point signed distance, step for step, so a
title card mark is the loader mark pixel for pixel. Rust integer division
truncates toward zero and isqrt floors; both are kept here (tdiv, isqrt), as
numpy floor division would move every negative distance by one."""

import numpy as np

from .brand import load


def tdiv(a, b):
    """a / b truncated toward zero, as Rust divides i64."""
    a, b = np.asarray(a, dtype=np.int64), np.asarray(b, dtype=np.int64)
    q = np.abs(a) // np.abs(b)
    return np.where((a < 0) ^ (b < 0), -q, q)


def isqrt(v):
    """Floor of the square root of each v (v >= 0), exact."""
    v = np.asarray(v, dtype=np.int64)
    r = np.floor(np.sqrt(v.astype(np.float64))).astype(np.int64)
    r = np.where(r * r > v, r - 1, r)
    r = np.where((r + 1) * (r + 1) <= v, r + 1, r)
    return r


def ellipse(px, py, rx, ry):
    a = tdiv(px * 65_536, rx)
    b = tdiv(py * 65_536, ry)
    k0 = isqrt(a * a + b * b)
    c = tdiv(px * (1 << 32), rx * rx)
    d = tdiv(py * (1 << 32), ry * ry)
    k1 = isqrt(c * c + d * d)
    safe = np.where(k1 == 0, 1, k1)
    return np.where(k1 == 0, -min(rx, ry), tdiv(k0 * (k0 - 65_536), safe))


def segment(px, py, a, b, half):
    dx, dy = b[0] - a[0], b[1] - a[1]
    length = int(isqrt(dx * dx + dy * dy))
    qx, qy = px - a[0], py - a[1]
    along = tdiv(qx * dx + qy * dy, length)
    across = np.abs(tdiv(qx * dy - qy * dx, length))
    return np.maximum(np.maximum(across - half, -along), along - length)


def distance(size, brand=None, pad=0):
    """Signed distance from each pixel centre of a size x size box to the
    mark edge, in 256ths of a pixel, negative inside: Mark::distance. With
    `pad`, the field runs `pad` pixels past the box on every side, the same
    mark in the same place, for a glow that reaches outside it."""
    m = (brand or load()).mark
    box = m["BOX"]
    s = max(1, int(size))
    idx = np.arange(-pad, s + pad, dtype=np.int64)
    ux = tdiv((idx[None, :] * 256 + 128) * box, s)
    uy = tdiv((idx[:, None] * 256 + 128) * box, s)
    ux, uy = np.broadcast_arrays(ux, uy)
    c = box // 2 * 256
    ring = np.abs(ellipse(ux - c, uy - c, m["RING_RX"] * 256, m["RING_RY"] * 256)) - m["RING_STROKE"] * 128
    a = (m["SLASH_FROM"][0] * 256, m["SLASH_FROM"][1] * 256)
    b = (m["SLASH_TO"][0] * 256, m["SLASH_TO"][1] * 256)
    slash = segment(ux, uy, a, b, m["SLASH_STROKE"] * 128)
    return tdiv(np.minimum(ring, slash) * s, box)


def coverage(size, brand=None):
    """How much of each pixel the mark covers, 0 to 255: Mark::coverage."""
    return np.clip(128 - distance(size, brand), 0, 255).astype(np.uint8)


def glow(size, reach, brand=None, pad=0):
    """The glow at each pixel, 0 to 255, falling off as the square of the
    distance over `reach` pixels: Mark::glow, over a field padded by `pad`."""
    d = np.maximum(distance(size, brand, pad), 0)
    r = max(1, int(reach)) * 256
    f = tdiv((r - d) * 255, r)
    return np.where(d >= r, 0, tdiv(f * f, 255)).astype(np.uint8)
