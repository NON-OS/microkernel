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
//! The night behind the city: a sky deepening from the warm haze the city
//! throws up near the horizon to indigo overhead, a fixed field of stars,
//! and a crescent moon with its halo. Nothing in it moves; only records do.

use super::building::scramble;
use super::frame::{mix, Frame};

/// The colour stops of the sky, top to bottom, at even heights.
pub const STOPS: [u32; 4] = [0xFF05_0814, 0xFF0D_1430, 0xFF1F_1F44, 0xFF3A_2C4C];
pub const MOON: u32 = 0xFFF3_ECD8;
pub const MOONLIGHT: u32 = 0xFF8A_9AD0;
pub const STAR: u32 = 0xFFE8_ECFF;

/// The sky colour at row `y` of `h`.
pub fn tone(y: i32, h: i32) -> u32 {
    let span = (STOPS.len() as i32 - 1) * 256;
    let at = (y.clamp(0, h) * span / h.max(1)) as u32;
    let i = ((at / 256) as usize).min(STOPS.len() - 2);
    mix(STOPS[i], STOPS[i + 1], at - i as u32 * 256)
}

pub fn sky(f: &mut Frame) {
    let (w, h) = (f.width(), f.height());
    for y in 0..h {
        f.hspan(y, 0, w, tone(y, h));
    }
    let stars = (w * h / 1400).max(0) as u32;
    for n in 0..stars {
        let x = (scramble(n, 11, 3) % w.max(1) as u32) as i32;
        let y = (scramble(n, 17, 5) % (h.max(1) as u32 * 2 / 3)) as i32;
        let bright = 60 + scramble(n, 23, 7) % 196;
        // Fainter toward the horizon, where the haze of the city hides them.
        let fade = bright * (h - y) as u32 / h.max(1) as u32;
        f.add_px(x, y, STAR, fade);
        if bright > 236 {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                f.add_px(x + dx, y + dy, STAR, fade / 3);
            }
        }
    }
    moon(f, w * 41 / 50, h * 3 / 20, (h / 30).max(3));
}

/// A crescent: the disc, the dark of its shadowed part, and its halo.
fn moon(f: &mut Frame, cx: i32, cy: i32, r: i32) {
    f.glow(cx, cy, r * 6, MOONLIGHT, 46, 256);
    let (sx, sy) = (cx + r * 2 / 5, cy - r / 4);
    for dy in -r..=r {
        for dx in -r..=r {
            let d = dx * dx + dy * dy;
            if d > r * r {
                continue;
            }
            let (ex, ey) = (cx + dx - sx, cy + dy - sy);
            let shadowed = ex * ex + ey * ey < r * r;
            let edge = (r * r - d) * 256 / (r * r).max(1);
            let c = if shadowed { mix(STOPS[1], MOON, 22) } else { MOON };
            if let Some(p) = f.get(cx + dx, cy + dy) {
                f.put(cx + dx, cy + dy, mix(p, c, (edge as u32 * 4).min(256)));
            }
        }
    }
}
