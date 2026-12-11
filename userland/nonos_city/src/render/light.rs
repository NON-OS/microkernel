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
//! Light: the moon stands behind the left shoulder of the viewer, so roofs take
//! it full, the left walls most of it and the right walls little. Glows add
//! light rather than paint over, so a window or a lamp brightens whatever
//! is behind it.

use super::frame::{mix, Frame};

/// What each face keeps of the colour of its material, of 256.
pub const ROOF: u32 = 256;
pub const LEFT: u32 = 196;
pub const RIGHT: u32 = 132;

/// `c` with each channel scaled by `num` of 256, lifted a little toward
/// the sky blue so shadowed faces stay cool rather than going grey.
pub fn face(c: u32, num: u32) -> u32 {
    let s = mix(0xFF00_0000, c, num);
    let cool = (256 - num.min(256)) / 6;
    add(s, 0xFF10_1830, cool)
}

/// Adds `alpha` of 256 of `c` to `dst`, each channel saturating.
pub fn add(dst: u32, c: u32, alpha: u32) -> u32 {
    let ch = |shift: u32| {
        let d = (dst >> shift) & 0xFF;
        let s = (((c >> shift) & 0xFF) * alpha.min(256)) >> 8;
        (d + s).min(0xFF) << shift
    };
    0xFF00_0000 | ch(16) | ch(8) | ch(0)
}

impl Frame<'_> {
    pub fn add_px(&mut self, x: i32, y: i32, c: u32, alpha: u32) {
        if let Some(p) = self.get(x, y) {
            self.put(x, y, add(p, c, alpha));
        }
    }

    /// A round glow at (cx, cy) of radius `r`, `alpha` at its middle and
    /// falling off with the square of the distance; `squash` of 256 flattens
    /// it vertically, as a pool of light lies on the ground.
    pub fn glow(&mut self, cx: i32, cy: i32, r: i32, c: u32, alpha: u32, squash: u32) {
        if r <= 0 {
            return;
        }
        let ry = (r * squash as i32 / 256).max(1);
        let rr = (r * r) as i64;
        // 256 / rr as a 32-bit fraction, so each pixel multiplies, not divides.
        let inv = (256i64 << 32) / rr;
        for dy in -ry..=ry {
            let sy = dy as i64 * r as i64 / ry as i64;
            let y = cy + dy;
            if y < 0 || y >= self.height() {
                continue;
            }
            let reach = super::shapes::isqrt(rr - sy * sy);
            for dx in -reach..=reach {
                let d = dx as i64 * dx as i64 + sy * sy;
                let fall = (((rr - d).max(0) * inv) >> 32) as u32;
                self.add_px(cx + dx, y, c, (alpha * fall * fall) >> 16);
            }
        }
    }
}
