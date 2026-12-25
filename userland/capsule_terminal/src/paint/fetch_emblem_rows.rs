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

//! The splash's emblem with each pixel's cover counted exactly as `cover_at`
//! counts it, a row of samples at a time. Each look (the face, a step of its
//! side, the face one pixel up and left for the lit edge) samples every pixel
//! at the same four offsets, so its samples across the picture are one sorted
//! row of `4 w` points, at the very points `cover_at` takes. On such a row
//! the zero's outline and its counter each hold on one run about `CX`, and
//! the slash on one run: every step of their arithmetic, rounding included,
//! only grows or only shrinks along the row. Each run's ends are found by
//! halving, with the shape's own tests.

use alloc::vec;
use alloc::vec::Vec;

use crate::command::builtin::neofetch::emblem_light::{Look, STEPS};
use crate::command::builtin::neofetch::emblem_shape::*;

pub const LOOKS: usize = STEPS as usize + 2;

/// Where a look's covers are in a row from `Rows::row`.
pub fn slot(look: Look) -> usize {
    match look {
        Look::Side(step) => step as usize,
        Look::Lit => LOOKS - 1,
    }
}

/// How far look `n` moves the area back, up and left, and then down the side.
fn moves(n: usize) -> (f32, f32) {
    match n {
        n if n < LOOKS - 1 => (0.0, n as f32 / 2.0),
        _ => (1.0, 0.0),
    }
}

pub struct Rows {
    w: usize,
    size: (f32, f32),
    /// Each look's samples across, `4 w` a look, and where each passes `CX`.
    xs: Vec<f32>,
    mids: [usize; LOOKS],
    /// One look's four rows of samples, a bit each.
    bits: Vec<u64>,
    /// Where each look's runs ended on its last row, where the next row's
    /// are looked for first.
    ends: [Ends; LOOKS],
}

/// The ends of a row's runs: the outline's, the counter's, the slash's.
type Ends = [usize; 6];

impl Rows {
    /// The samples for a picture `w` pixels wide, each `size` in the emblem's
    /// pixels; none when they do not come out in order.
    pub fn new(w: usize, size: (f32, f32)) -> Option<Self> {
        let mut xs = Vec::with_capacity(LOOKS * 4 * w);
        let mut mids = [0; LOOKS];
        for (n, mid) in mids.iter_mut().enumerate() {
            let (back, shift) = moves(n);
            let at = xs.len();
            for u in 0..w {
                let fx = u as f32 * size.0 - back;
                xs.extend((0..4).map(|i| sample_x(fx, size.0, shift, i)));
            }
            let row = &xs[at..];
            if row.windows(2).any(|p| p[0] > p[1]) {
                return None;
            }
            *mid = row.partition_point(|&x| x < CX);
        }
        let bits = vec![0; 4 * (4 * w).div_ceil(64)];
        Some(Rows { w, size, xs, mids, bits, ends: [[0; 6]; LOOKS] })
    }

    /// How much of each pixel of row `v` the face covers for every look, in
    /// sixteenths: `w` a look, in the looks' order.
    pub fn row(&mut self, v: u32, covers: &mut [u8]) {
        let (w, words) = (self.w, (4 * self.w).div_ceil(64));
        for (n, out) in covers.chunks_exact_mut(w).enumerate().take(LOOKS) {
            let (back, shift) = moves(n);
            let (xs, mid) = (&self.xs[n * 4 * w..(n + 1) * 4 * w], self.mids[n]);
            let fy = v as f32 * self.size.1 - back;
            self.bits.fill(0);
            for (j, bits) in self.bits.chunks_exact_mut(words).enumerate() {
                let y = sample_y(fy, self.size.1, shift, j);
                mark(xs, mid, y, bits, &mut self.ends[n]);
            }
            // Sixteen pixels a word: each nibble's bits counted, even and odd
            // nibbles summed apart in bytes over the four rows.
            for (k, out) in out.chunks_mut(16).enumerate() {
                let (mut even, mut odd) = (0u64, 0u64);
                for j in 0..4 {
                    let x = self.bits[j * words + k];
                    let x = x - (x >> 1 & 0x5555_5555_5555_5555);
                    let x = (x & 0x3333_3333_3333_3333) + (x >> 2 & 0x3333_3333_3333_3333);
                    even += x & 0x0F0F_0F0F_0F0F_0F0F;
                    odd += x >> 4 & 0x0F0F_0F0F_0F0F_0F0F;
                }
                for (i, px) in out.iter_mut().enumerate() {
                    *px = ((if i % 2 == 0 { even } else { odd }) >> (i / 2 * 8)) as u8;
                }
            }
        }
    }
}

/// Mark in `bits` each sample of the row `xs` at `y` that is on the face:
/// within the outline and not the counter, or on the slash. `mid` is the
/// first sample at or past `CX`; `ends` the runs' ends on the row before.
fn mark(xs: &[f32], mid: usize, y: f32, bits: &mut [u64], ends: &mut Ends) {
    let n = xs.len();
    let mut zero = |counter: bool, at: usize| {
        let on = |k: usize| in_zero(xs[k], y, counter);
        // Left of `CX` a run ends at it, right of it a run begins there.
        ends[at] = near(0, mid, ends[at], |k| !on(k));
        ends[at + 1] = near(mid, n, ends[at + 1], on);
        (ends[at], ends[at + 1])
    };
    let (outline, counter) = (zero(false, 0), zero(true, 2));
    fill(bits, outline.0, outline.1.min(counter.0));
    fill(bits, outline.0.max(counter.1), outline.1);
    // Along and across both grow along the row: past the slash's near edges,
    // then short of its far ones.
    ends[4] = near(0, n, ends[4], |k| {
        let (along, across) = slash_at(xs[k], y);
        across < -SLASH_W || along < -SLASH_L
    });
    ends[5] = near(0, n, ends[5], |k| {
        let (along, across) = slash_at(xs[k], y);
        across <= SLASH_W && along <= SLASH_L
    });
    fill(bits, ends[4], ends[5]);
}

/// The same as `first`, looked for outward from `hint` in steps that double.
fn near(lo: usize, hi: usize, hint: usize, holds: impl Fn(usize) -> bool) -> usize {
    let at = hint.clamp(lo, hi);
    let mut step = 1;
    if at < hi && holds(at) {
        let mut from = at + 1;
        loop {
            let p = from + step - 1;
            if p >= hi {
                return first(from, hi, holds);
            }
            if !holds(p) {
                return first(from, p, holds);
            }
            (from, step) = (p + 1, step * 2);
        }
    }
    let mut to = at;
    loop {
        if to < lo + step {
            return first(lo, to, holds);
        }
        let p = to - step;
        if holds(p) {
            return first(p + 1, to, holds);
        }
        (to, step) = (p, step * 2);
    }
}

/// The first of `lo..hi` where `holds` stops holding, given that it holds
/// on a run from `lo` and nowhere after it; `hi` when it holds on them all.
fn first(mut lo: usize, mut hi: usize, holds: impl Fn(usize) -> bool) -> usize {
    while lo < hi {
        let m = lo + (hi - lo) / 2;
        if holds(m) {
            lo = m + 1;
        } else {
            hi = m;
        }
    }
    lo
}

/// Set bits `lo..hi` of `row`, a word at a time; none when `hi <= lo`.
fn fill(row: &mut [u64], mut lo: usize, hi: usize) {
    while lo < hi {
        let end = hi.min((lo / 64 + 1) * 64);
        let n = end - lo;
        let ones = if n == 64 { u64::MAX } else { (1 << n) - 1 };
        row[lo / 64] |= ones << (lo % 64);
        lo = end;
    }
}
