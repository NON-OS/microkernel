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
//! The grade two per-pixel sums (grade.rs): a lit pixel kept fading into
//! the next frame, and a pixel dimmed for the scanline.

/// `now` with `last` kept at `persist` of 256, channel by channel: the brighter
/// of the two, so a lit cell fades over frames instead of going out at once.
pub fn persist(now: u32, last: u32, persist: u32) -> u32 {
    let ch = |s: u32| {
        let held = ((last >> s) & 0xFF) * persist / 256;
        ((now >> s) & 0xFF).max(held) << s
    };
    ch(16) | ch(8) | ch(0)
}

/// `c` at `k` of 256 of its brightness.
pub fn scale(c: u32, k: u32) -> u32 {
    let ch = |s: u32| ((((c >> s) & 0xFF) * k / 256) & 0xFF) << s;
    ch(16) | ch(8) | ch(0)
}

/// The brighter of `a` and `b`, channel by channel.
pub fn brighter(a: u32, b: u32) -> u32 {
    let ch = |s: u32| ((a >> s) & 0xFF).max((b >> s) & 0xFF) << s;
    ch(16) | ch(8) | ch(0)
}

/// Pixel (x, y) of a `w` by `h` frame graded `c`, kept at `k` of 256 over
/// its trail in `last`: a cell a pixel, or with `halved` a cell to each 2x2
/// block. Every pixel of a block reads what its cell held from the frame
/// before; the brightest result of the block, gathered a row at a time in `acc`,
/// is written into the cell once its last pixel is graded.
pub fn trail(
    (last, acc): (&mut [u32], &mut [u32]),
    c: u32,
    k: u32,
    (x, y): (usize, usize),
    (w, h, halved): (usize, usize, bool),
) -> u32 {
    let s = halved as usize;
    let i = (y >> s) * ((w + s) >> s) + (x >> s);
    let c = persist(c, last[i], k);
    if s == 0 {
        last[i] = c;
        return c;
    }
    let a = &mut acc[x >> 1];
    *a = if x & 1 == 0 && y & 1 == 0 { c } else { brighter(*a, c) };
    if (y & 1 == 1 || y + 1 == h) && (x & 1 == 1 || x + 1 == w) {
        last[i] = *a;
    }
    c
}

/// The cells a trail of a `w` by `h` frame holds.
pub fn cells(w: usize, h: usize, halved: bool) -> usize {
    let s = halved as usize;
    ((w + s) >> s) * ((h + s) >> s)
}
