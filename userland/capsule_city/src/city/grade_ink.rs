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
    brighter(now, scale(last, persist))
}

/// `c` at `k` of 256 of its brightness, `k` at most 256: each channel times
/// `k` over 256, red and blue in one product and green in another, each
/// channel's product in 16 bits of its own, so the bits are those of the
/// channels taken one at a time.
pub fn scale(c: u32, k: u32) -> u32 {
    let rb = ((c & 0x00FF_00FF) * k >> 8) & 0x00FF_00FF;
    let g = ((c & 0x0000_FF00) * k >> 8) & 0x0000_FF00;
    rb | g
}

/// The brighter of `a` and `b`, channel by channel, the byte above them
/// dropped: written a byte at a time, so the compiler can take each pair in
/// one unsigned byte max.
pub fn brighter(a: u32, b: u32) -> u32 {
    let (a, b) = (a.to_le_bytes(), b.to_le_bytes());
    u32::from_le_bytes([a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2]), 0])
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
