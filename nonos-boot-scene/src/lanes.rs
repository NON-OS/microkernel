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

//! Three channels to a word in 16 bit lanes, and the tables that map frame
//! pixels to samples along an axis.

use alloc::vec::Vec;

pub const NONE: u32 = u32::MAX;

/// For each of `n` frame pixels along an axis: the sample it reads and its
/// weight toward the next, in 256ths; NONE where it falls outside.
pub fn axis(n: usize, scale: f32, off: f32, max: usize) -> Vec<(u32, u32)> {
    (0..n)
        .map(|i| {
            let f = (i as f32 + 0.5 - off) * scale - 0.5;
            if f < 0.0 || f >= (max - 1) as f32 {
                (NONE, 0)
            } else {
                (f as u32, ((f - (f as u32) as f32) * 256.0) as u32)
            }
        })
        .collect()
}

/// From `a` toward `b` by `t` of 256, all three lanes in one multiply; no
/// lane can carry into the next.
#[inline(always)]
pub fn lerp(a: u64, b: u64, t: u32) -> u64 {
    let t = t as u64;
    ((a * (256 - t) + b * t) >> 8) & 0x00FF_00FF_00FF
}

/// Each lane over 255 back to 255.
#[inline(always)]
pub fn sat(c: u64) -> u64 {
    let lane = |s: u32| ((c >> s) & 0x1FF).min(255) << s;
    lane(32) | lane(16) | lane(0)
}
