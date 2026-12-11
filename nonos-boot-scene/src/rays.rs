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

//! Light rays in screen space: each pixel walks toward the light, gathering
//! the light it passes, fading as it goes.

use alloc::vec;
use alloc::vec::Vec;

use crate::math::{v3, V3};

/// Rays from (cx, cy), in quarter pixels: each sample walks toward the
/// light, gathering what shines along the way, fading as it goes.
pub fn rays(src: &[V3], w: usize, h: usize, cx: f32, cy: f32) -> Vec<V3> {
    let mut out = vec![v3(0.0, 0.0, 0.0); w * h];
    for y in 0..h {
        for x in 0..w {
            let (dx, dy) = ((cx - x as f32) / 32.0, (cy - y as f32) / 32.0);
            let (mut px, mut py, mut decay, mut acc) = (x as f32, y as f32, 1.0, v3(0.0, 0.0, 0.0));
            for _ in 0..32 {
                px += dx;
                py += dy;
                let (sx, sy) = (px as usize, py as usize);
                if sx < w && sy < h {
                    acc = acc + src[sy * w + sx] * decay;
                }
                decay *= 0.94;
            }
            out[y * w + x] = acc * (1.0 / 32.0);
        }
    }
    out
}
