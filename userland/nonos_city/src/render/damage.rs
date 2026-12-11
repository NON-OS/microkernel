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
//! What failing tests do to a building: a crack down its wall and smoke
//! rising from its roof, both fixed by the building and the clock alone.

use super::building::scramble;
use super::frame::Frame;
use super::palette::{CRACK, SMOKE};
use super::prism::{eave, Prism};

/// A zigzag down the left wall, its path set by the id of the building; none on
/// a wall too short, or too narrow to hold a pixel inside its edge (a
/// building drawn small, in a small window).
pub fn cracks(f: &mut Frame, p: &Prism, id: u32) {
    if p.h < 4 || p.a < 2 {
        return;
    }
    let mut dx = -p.a / 2 - (scramble(id, 1, 0) % 3) as i32;
    for y in 0..p.h {
        if y % 3 == 0 {
            dx += if scramble(id, y as u32, 7).is_multiple_of(2) { 1 } else { -1 };
            dx = dx.clamp(-p.a + 1, -1);
        }
        f.put(p.cx + dx, eave(p, dx) + y, CRACK);
    }
}

/// Three puffs climbing from the roof and fading, one every 600 ms.
pub fn smoke(f: &mut Frame, p: &Prism, now: u64, id: u32) {
    let roof = p.cy - p.h;
    for k in 0..3u64 {
        let phase = ((now + k * 600 + id as u64 * 97) % 1800) as i32;
        let rise = phase * (p.a * 2 + 6) / 1800;
        let r = 1 + phase / 600;
        let alpha = (256 - phase * 256 / 1800).max(0) as u32 / 2;
        let x = p.cx + ((scramble(id, k as u32, 3) % 5) as i32 - 2) + rise / 4;
        let y = roof - rise;
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy <= r * r {
                    f.blend(x + dx, y + dy, SMOKE, alpha);
                }
            }
        }
    }
}
