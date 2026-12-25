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

//! A rounded corner's coverage takes a square root only within a pixel of
//! the curve (toolkit paint/radius.rs). Every pixel of every corner of every
//! radius up to 199, and of boxes thinner than their radius, takes the same
//! coverage as when the root was taken for each.

use nonos_toolkit::paint::radius::{coverage, isqrt};

/// The coverage as it was worked out before: a root for every pixel.
fn rooted(px: u32, py: u32, w: u32, h: u32, r: u32) -> u32 {
    if r == 0 || px >= w || py >= h {
        return 255;
    }
    let off = |p: u32, span: u32| {
        let c = p * 256 + 128;
        let edge = r * 256;
        edge.saturating_sub(c).max((edge + c).saturating_sub(span * 256)) as u64
    };
    let (dx, dy) = (off(px, w), off(py, h));
    if dx == 0 || dy == 0 {
        return 255;
    }
    (r * 256 + 128).saturating_sub(isqrt(dx * dx + dy * dy)).min(255)
}

#[test]
fn every_corner_pixel_is_covered_as_with_a_root_for_each() {
    for r in 0..200u32 {
        for (w, h) in [(2 * r + 3, 2 * r + 5), (r + 1, 2 * r + 1), (3, 2 * r + 7)] {
            for py in 0..h.min(r + 2) {
                for px in 0..w {
                    let (now, then) = (coverage(px, py, w, h, r), rooted(px, py, w, h, r));
                    assert_eq!(now, then, "radius {r}, {w}x{h}, pixel ({px}, {py})");
                }
            }
        }
    }
}
