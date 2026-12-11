// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The distance functions the mark is built from, in fixed point: every
//! length in 256ths of a box unit.

/// Integer square root, rounded down.
pub fn isqrt(v: u64) -> u64 {
    if v < 2 {
        return v;
    }
    let mut x = 1u64 << ((64 - v.leading_zeros()) / 2 + 1);
    loop {
        let y = (x + v / x) / 2;
        if y >= x {
            return x;
        }
        x = y;
    }
}

/// Signed distance from (px, py), relative to the centre, to the ellipse of
/// radii (rx, ry): the first order estimate k0 (k0 - 1) / k1, where k0 is
/// the scaled radius of the point and k1 its gradient. Exact on the axes and
/// within a fraction of a pixel near the curve, which is where it shades.
pub fn ellipse(px: i64, py: i64, rx: i64, ry: i64) -> i64 {
    let a = px * 65_536 / rx;
    let b = py * 65_536 / ry;
    let k0 = isqrt((a * a + b * b) as u64) as i64;
    let c = px * (1 << 32) / (rx * rx);
    let d = py * (1 << 32) / (ry * ry);
    let k1 = isqrt((c * c + d * d) as u64) as i64;
    if k1 == 0 {
        return -rx.min(ry);
    }
    k0 * (k0 - 65_536) / k1
}

/// Signed distance from (px, py) to a bar from `a` to `b` with flat ends,
/// `half` wide on each side of its axis.
pub fn segment(px: i64, py: i64, a: (i64, i64), b: (i64, i64), half: i64) -> i64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = isqrt((dx * dx + dy * dy) as u64) as i64;
    let (qx, qy) = (px - a.0, py - a.1);
    let along = (qx * dx + qy * dy) / len;
    let across = ((qx * dy - qy * dx) / len).abs();
    (across - half).max(-along).max(along - len)
}
