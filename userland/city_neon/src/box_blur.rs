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
//! The box blur of a bloom layer (Layer::blur): each pixel the mean of the
//! 2r + 1 pixels round it along its row, then down its column, the window
//! cut at the edges and the sum still divided by 2r + 1. Each window sum
//! is carried from that of the last one, one pixel in and one out, so a pass costs
//! the same at any radius; the column pass carries one sum a column down the
//! rows, reading memory in order. Sums of whole numbers in either order are
//! the same, so it gives the picture the window summed whole gives.

use alloc::vec::Vec;

/// Blur the `w` by `h` pixels of `px` by `r` each way, in place.
pub fn blur(px: &mut [[u32; 3]], (w, h): (usize, usize), r: usize) {
    match r {
        1 => blur_by::<1>(px, w, h),
        2 => blur_by::<2>(px, w, h),
        3 => blur_by::<3>(px, w, h),
        _ => blur_any(px, w, h, r),
    }
}

/// `blur` at a radius known when built, so each mean divides by a constant.
fn blur_by<const R: usize>(px: &mut [[u32; 3]], w: usize, h: usize) {
    blur_any(px, w, h, R)
}

#[inline(always)]
fn blur_any(px: &mut [[u32; 3]], w: usize, h: usize, r: usize) {
    if w == 0 || h == 0 {
        return;
    }
    let n = (2 * r + 1) as u32;
    let add = |s: &mut [u32; 3], p: [u32; 3]| (0..3).for_each(|c| s[c] += p[c]);
    let sub = |s: &mut [u32; 3], p: [u32; 3]| (0..3).for_each(|c| s[c] -= p[c]);
    let mut tmp: Vec<[u32; 3]> = alloc::vec![[0; 3]; w * h];
    for (row, out) in px.chunks_exact(w).zip(tmp.chunks_exact_mut(w)) {
        let mut s = [0u32; 3];
        row[..(r + 1).min(w)].iter().for_each(|&p| add(&mut s, p));
        for x in 0..w {
            out[x] = s.map(|v| v / n);
            if x + r + 1 < w {
                add(&mut s, row[x + r + 1]);
            }
            if x >= r {
                sub(&mut s, row[x - r]);
            }
        }
    }
    let mut cols: Vec<[u32; 3]> = alloc::vec![[0; 3]; w];
    for row in tmp.chunks_exact(w).take(r + 1) {
        cols.iter_mut().zip(row).for_each(|(s, &p)| add(s, p));
    }
    for y in 0..h {
        for (o, s) in px[y * w..(y + 1) * w].iter_mut().zip(&cols) {
            *o = s.map(|v| v / n);
        }
        if y + r + 1 < h {
            cols.iter_mut()
                .zip(&tmp[(y + r + 1) * w..(y + r + 2) * w])
                .for_each(|(s, &p)| add(s, p));
        }
        if y >= r {
            cols.iter_mut().zip(&tmp[(y - r) * w..(y - r + 1) * w]).for_each(|(s, &p)| sub(s, p));
        }
    }
}
