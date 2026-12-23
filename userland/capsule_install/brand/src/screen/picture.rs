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

//! A small picture on a screen, held at half the size of a wallpaper.

use alloc::vec::Vec;

use super::canvas::Canvas;

pub const SIZE: (u32, u32) = (960, 540);
const COUNT: usize = (SIZE.0 * SIZE.1) as usize;

/// A wallpaper's pixels at `SIZE`, each the mean of four; `None` when there
/// is no memory for them.
pub fn half(px: &[u32]) -> Option<Vec<u32>> {
    let (w, row) = (SIZE.0 as usize, 2 * SIZE.0 as usize);
    if px.len() < 4 * COUNT {
        return None;
    }
    let mut out = Vec::new();
    out.try_reserve_exact(COUNT).ok()?;
    out.extend((0..COUNT).map(|i| {
        let at = i / w * 2 * row + i % w * 2;
        let four = [px[at], px[at + 1], px[at + row], px[at + row + 1]];
        let mean = |s: u32| four.iter().map(|p| p >> s & 0xFF).sum::<u32>() / 4;
        0xFF00_0000 | mean(16) << 16 | mean(8) << 8 | mean(0)
    }));
    Some(out)
}

/// Draw a picture of `SIZE` over `w` by `h` pixels at (x, y).
pub fn draw(cv: &mut Canvas, px: &[u32], (x, y): (u32, u32), (w, h): (u32, u32)) {
    if px.len() < COUNT {
        return;
    }
    let at = |d: u32, to: u32, from: u32| (d * (from - 1) * 256) / to.saturating_sub(1).max(1);
    for dy in 0..h.min(cv.l.height.saturating_sub(y)) {
        let sy = at(dy, h, SIZE.1);
        let top = &px[(sy >> 8) as usize * SIZE.0 as usize..];
        let next = if (sy >> 8) + 1 < SIZE.1 { SIZE.0 as usize } else { 0 };
        let line = (y + dy) as usize * cv.spx + x as usize;
        for dx in 0..w.min(cv.l.width.saturating_sub(x)) {
            let sx = at(dx, w, SIZE.0);
            let (i, j) = ((sx >> 8) as usize, ((sx >> 8) + 1).min(SIZE.0 - 1) as usize);
            let upper = mix(top[i], top[j], sx & 0xFF);
            let lower = mix(top[i + next], top[j + next], sx & 0xFF);
            if let Some(p) = cv.buf.get_mut(line + dx as usize) {
                *p = mix(upper, lower, sy & 0xFF);
            }
        }
    }
}

fn mix(a: u32, b: u32, t: u32) -> u32 {
    let ch = |s: u32| (((a >> s) & 0xFF) * (256 - t) + ((b >> s) & 0xFF) * t) >> 8;
    0xFF00_0000 | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}
