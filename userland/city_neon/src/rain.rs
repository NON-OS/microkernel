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
//! Rain (art bible, section 3): thin streaks at one slant, two across for
//! seven down, faint over the dark and bright where they cross light, each
//! falling at its own pace from the clock so a frame is the same at the
//! same moment. Rain can be on or off; the night is always night.

use nonos_city::render::building::scramble;

use super::palette::*;

/// Streaks per hundred thousand pixels, and the length of a streak.
const DENSITY: usize = 90;
const LENGTH: i64 = 7;

pub fn rain(out: &mut [u32], w: usize, h: usize, now: u64) {
    let n = w * h * DENSITY / 100_000;
    for s in 0..n as u32 {
        let x0 = (scramble(s, 1, 2) as usize % (w + 40)) as i64 - 20;
        let speed = 260 + (scramble(s, 3, 4) % 140) as u64;
        let fall = (scramble(s, 5, 6) as u64 + now * speed / 1000) % (h as u64 + 40);
        let y0 = fall as i64 - 20;
        for k in 0..LENGTH {
            let (x, y) = (x0 - (y0 + k) * 2 / 7, y0 + k);
            if x < 0 || y < 0 || x >= w as i64 || y >= h as i64 {
                continue;
            }
            let i = y as usize * w + x as usize;
            let under = out[i] & 0x00FF_FFFF;
            let bright = 50 + luma(under) / 2;
            out[i] = 0xFF00_0000 | add(under, scale(MIST, bright * (k as u32 + 1) / LENGTH as u32));
        }
    }
}
