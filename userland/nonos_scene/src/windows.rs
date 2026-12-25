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

//! The towers' windows. Window n (from 1, numbered west to east) is in
//! group (n - 1) % 6, so each group's windows are spread along the city,
//! and a group's windows light one after another as its level rises.

use alloc::vec::Vec;

use crate::npx::Image;
use crate::WINDOWS;

/// Windows a group holds at most, for the order they light in.
const DEEP: f32 = 6.0;

/// Whether window `n` is lit with the groups at `level`.
pub fn lit(n: u8, level: &[f32]) -> bool {
    if n == 0 {
        return true;
    }
    let (group, rank) = ((n as usize - 1) % WINDOWS, (n as usize - 1) / WINDOWS);
    level.get(group).copied().unwrap_or(0.0) >= (rank as f32 + 1.0) / (DEEP + 1.0)
}

/// How many of each group's windows are lit: what the backdrop shows.
pub fn shown(level: &[f32]) -> [u8; WINDOWS] {
    let mut out = [0; WINDOWS];
    for (g, o) in out.iter_mut().enumerate() {
        *o = (1..=DEEP as u8).filter(|r| level[g] >= *r as f32 / (DEEP + 1.0)).count() as u8;
    }
    out
}

/// Each window's centre, by number less one, from the window map.
pub fn centres(map: &Image) -> Vec<(i16, i16)> {
    let mut sum: Vec<(u32, u32, u32)> = alloc::vec![(0, 0, 0); 255];
    for y in 0..map.h {
        for (x, &n) in map.row(0, y).iter().enumerate() {
            let n = n as usize;
            if n > 0 {
                let s = &mut sum[n - 1];
                *s = (s.0 + x as u32, s.1 + y as u32, s.2 + 1);
            }
        }
    }
    let found = sum.iter().take_while(|s| s.2 > 0).count();
    sum[..found].iter().map(|s| ((s.0 / s.2) as i16, (s.1 / s.2) as i16)).collect()
}
