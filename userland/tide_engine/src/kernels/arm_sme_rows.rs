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
//! Sixteen weight rows against a packed batch on the streaming unit. The
//! rows' values are laid out as the outer products read them (four values
//! of each of the sixteen rows side by side, step after step), once per
//! task; each 256 values' chunk sums come back from one streaming run, and
//! each block folds with the shared steps in block order, every output
//! with the bits of its row kernel. The K-quants are in `arm_sme_k`.

use super::arm_sme::{sums, PASS_BYTES};
use super::batch::ActRow;
use super::fold::q8_0_term;
use super::tiles::TILE_ROWS as T;
use crate::quant::q8_0;
use alloc::vec;
use alloc::vec::Vec;

pub(super) type Acc = [[f32; T]; T];

/// Values one streaming run covers: one K-quant block, or those of eight Q8_0.
const SPAN: usize = 256;

/// Sixteen rows' `len` values, each row given by `fill`, step-major.
pub(super) fn interleave(len: usize, fill: impl Fn(usize, &mut [i8])) -> Vec<i8> {
    let (mut wq, mut row) = (vec![0i8; T * len], vec![0i8; len]);
    for m in 0..T {
        fill(m, &mut row);
        for (step, four) in row.chunks_exact(4).enumerate() {
            wq[step * PASS_BYTES + 4 * m..][..4].copy_from_slice(four);
        }
    }
    wq
}

/// Every group of sixteen activations: the chunk sums of each span (`k` values
/// a chunk) handed to `fold` with the first value of the span, the group sums
/// then written to `out`, row-major, `acts.len()` per row.
pub(super) fn drive(
    wq: &[i8],
    len: usize,
    k: usize,
    acts: &[ActRow],
    packed: &[i8],
    out: &mut [f32],
    fold: impl Fn(&mut Acc, &[ActRow], usize, &[i32]),
) {
    let mut c = vec![0i32; SPAN / k * T * T];
    for (g, group) in acts.chunks(T).enumerate() {
        let mut acc: Acc = [[0.0; T]; T];
        for first in (0..len).step_by(SPAN) {
            let chunks = SPAN.min(len - first) / k;
            // SAFETY: the class is granted (`class_arm::available`); the
            // the chunks of the span lie inside `wq` (T len bytes) and the group
            // packed values (T len bytes from T g len); `c` holds them.
            unsafe {
                let a = packed.as_ptr().add(T * (g * len + first));
                sums(wq.as_ptr().add(T * first), a, chunks, k / 4, c.as_mut_ptr());
            }
            fold(&mut acc, group, first, &c[..chunks * T * T]);
        }
        for (m, row) in acc.iter().enumerate() {
            out[m * acts.len() + T * g..][..group.len()].copy_from_slice(&row[..group.len()]);
        }
    }
}

/// Each activation value of `pick`, zero past the end of the group.
pub(super) fn per_act(group: &[ActRow], pick: impl Fn(&ActRow) -> f32) -> [f32; T] {
    core::array::from_fn(|n| group.get(n).map_or(0.0, &pick))
}

pub(super) fn q8_0(w: &[u8], row_bytes: usize, acts: &[ActRow], packed: &[i8], out: &mut [f32]) {
    let len = row_bytes / q8_0::BLOCK * q8_0::QK;
    let wq = interleave(len, |m, row| {
        let src = &w[m * row_bytes..(m + 1) * row_bytes];
        for (blk, dst) in src.chunks_exact(q8_0::BLOCK).zip(row.chunks_exact_mut(q8_0::QK)) {
            dst.iter_mut().zip(&blk[2..]).for_each(|(d, v)| *d = *v as i8);
        }
    });
    drive(&wq, len, q8_0::QK, acts, packed, out, |acc, group, first, c| {
        for (i, c) in c.chunks_exact(T * T).enumerate() {
            let b = first / q8_0::QK + i;
            let da = per_act(group, |a| a.d[b]);
            for (m, row) in acc.iter_mut().enumerate() {
                let dw = q8_0::scale(&w[m * row_bytes + q8_0::BLOCK * b..]);
                for n in 0..T {
                    row[n] += q8_0_term(c[T * m + n], dw, da[n]);
                }
            }
        }
    });
}
