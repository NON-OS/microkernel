// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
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

/// The floor of the square root of `v`. Core's root starts from a table and
/// takes a few steps; a Newton loop here took one division a step, from `v`
/// down, and a window shadow's corners take two roots a pixel.
pub fn isqrt(v: u64) -> u32 {
    v.isqrt() as u32
}

pub fn clamp_radius(w: u32, h: u32, r: u32) -> u32 {
    let limit = if w < h { w } else { h } / 2;
    if r < limit {
        r
    } else {
        limit
    }
}

fn corner_off(p: u32, span: u32, r: u32) -> u32 {
    let c = p * 256 + 128;
    let edge = r * 256;
    let near = edge.saturating_sub(c);
    let far = (edge + c).saturating_sub(span * 256);
    if near > far {
        near
    } else {
        far
    }
}

pub fn coverage(px: u32, py: u32, w: u32, h: u32, r: u32) -> u32 {
    if r == 0 || px >= w || py >= h {
        return 255;
    }
    let dx = corner_off(px, w, r) as u64;
    let dy = corner_off(py, h, r) as u64;
    if dx == 0 || dy == 0 {
        return 255;
    }
    // The root is taken only within a pixel of the curve: nearer the centre
    // the pixel is whole, past the curve it is empty, and comparing squares
    // says which (floor(sqrt(d)) < k exactly when d < k * k).
    let (d2, edge) = (dx * dx + dy * dy, u64::from(r) * 256 + 128);
    if edge > 255 && d2 < (edge - 255) * (edge - 255) {
        return 255;
    }
    if d2 >= edge * edge {
        return 0;
    }
    let dist = isqrt(d2);
    let v = (r * 256 + 128).saturating_sub(dist);
    if v > 255 {
        255
    } else {
        v
    }
}
