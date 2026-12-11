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
//! The K-quants' sixteen rows on the streaming unit: unpacked to signed
//! bytes in the products' layout, each sub-block sums scaled per row in
//! integers, exactly, and each block folded with the shared steps.

use super::arm_sme_rows::{drive, interleave, per_act};
use super::batch::ActRow;
use super::fold::{q4_k_step, q6_k_step};
use super::tiles::TILE_ROWS as T;
use crate::quant::{q4_k, q6_k};

/// A block sums per row and activation: each chunk scaled by `scale`.
fn scaled(c: &[i32], scale: impl Fn(usize, usize) -> i32) -> [[i32; T]; T] {
    let mut isum = [[0i32; T]; T];
    for (s, c) in c.chunks_exact(T * T).enumerate() {
        for (m, sums) in isum.iter_mut().enumerate() {
            let sc = scale(m, s);
            for n in 0..T {
                sums[n] += sc * c[T * m + n];
            }
        }
    }
    isum
}

pub(super) fn q4_k(w: &[u8], row_bytes: usize, acts: &[ActRow], packed: &[i8], out: &mut [f32]) {
    let len = row_bytes / q4_k::BLOCK * q4_k::QK;
    let block = |m: usize, b: usize| &w[m * row_bytes + q4_k::BLOCK * b..][..q4_k::BLOCK];
    let wq = interleave(len, |m, row| {
        for (b, dst) in row.chunks_exact_mut(q4_k::QK).enumerate() {
            dst.iter_mut().zip(q4_k::unpack(block(m, b))).for_each(|(d, v)| *d = v as i8);
        }
    });
    drive(&wq, len, 32, acts, packed, out, |acc, group, first, c| {
        let b = first / q4_k::QK;
        let facts: [_; T] = core::array::from_fn(|m| {
            (q4_k::scales_mins(&block(m, b)[4..16]), q4_k::multipliers(block(m, b)))
        });
        let isum = scaled(c, |m, s| facts[m].0 .0[s] as i32);
        let da = per_act(group, |a| a.d[b]);
        for (n, a) in group.iter().enumerate() {
            for (m, row) in acc.iter_mut().enumerate() {
                let ((_, mn), (dw, mw)) = facts[m];
                let imin = (0..16).map(|j| a.bsums[16 * b + j] as i32 * mn[j / 2] as i32).sum();
                q4_k_step(&mut row[n], isum[m][n], imin, dw, mw, da[n]);
            }
        }
    });
}

pub(super) fn q6_k(w: &[u8], row_bytes: usize, acts: &[ActRow], packed: &[i8], out: &mut [f32]) {
    let len = row_bytes / q6_k::BLOCK * q6_k::QK;
    let block = |m: usize, b: usize| &w[m * row_bytes + q6_k::BLOCK * b..][..q6_k::BLOCK];
    let wq = interleave(len, |m, row| {
        for (b, dst) in row.chunks_exact_mut(q6_k::QK).enumerate() {
            dst.copy_from_slice(&q6_k::unpack(block(m, b)));
        }
    });
    drive(&wq, len, 16, acts, packed, out, |acc, group, first, c| {
        let b = first / q6_k::QK;
        let isum = scaled(c, |m, s| block(m, b)[192 + s] as i8 as i32);
        let da = per_act(group, |a| a.d[b]);
        for (m, row) in acc.iter_mut().enumerate() {
            let dw = q6_k::multiplier(block(m, b));
            for n in 0..T {
                q6_k_step(&mut row[n], isum[m][n], dw, da[n]);
            }
        }
    });
}
