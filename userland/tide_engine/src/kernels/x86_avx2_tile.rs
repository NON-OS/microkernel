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
//! The tile pass of AVX2 for Q4_K: eight rows a register (`x86_avx2_tile_pack`)
//! against the packed batch (`tiles::pack`), the four values of one activation
//! broadcast a step. The eight steps add of a sub-block in i16 (the lane of a step is
//! two products of at most 15 x 128, so eight steps stay under 2^15) and
//! one vpmaddwd scales them into i32, exact; the minimums' sums come from
//! the group of the activation sums the same way. Lane r then folds row r
//! block term in `fold::q4_k_step` order, so each output has the bits of
//! the row kernels. Q6_K takes `x86_avx2_tile_q6`, Q8_0 `q8`.

use super::batch::{ActRow, BatchKind};
use super::tiles::TILE_ROWS as T;
use super::x86_avx2_out::Out;
use super::x86_avx2_tile_pack::{eight, ROWS};
use super::x86_avx2_tile_sums::{mins, sums4};
use alloc::vec::Vec;
use core::arch::x86_64::*;
#[path = "x86_avx2_tile_q8.rs"]
mod q8;

/// Activations a row meets at a time on the row-by-row kinds.
const ACTS: usize = 32;

/// The table whole tiles of sixteen rows: `Kernels::rows` checked the
/// lengths and that `packed` is that of the batch.
pub(super) fn rows(
    kind: BatchKind,
    w: &[u8],
    row_bytes: usize,
    acts: &[ActRow],
    packed: &[i8],
    out: &mut [f32],
) {
    match kind {
        // SAFETY: reached only through the AVX2 and AVX-512BW tables, which
        // `kernels` hands out once CPUID shows AVX2 and F16C.
        BatchKind::Q4K => unsafe { q4_k(w, row_bytes, acts, packed, Out::Rows(out)) },
        // SAFETY: as Q4_K: those tables alone reach this. A single
        // activation, as in decode, keeps the row kernel: the tile pass
        // would spend a load on three empty activations.
        BatchKind::Q6K if acts.len() > 1 => unsafe {
            super::x86_avx2_tile_q6::q6_k(w, row_bytes, acts, packed, Out::Rows(out))
        },
        // SAFETY: as Q4_K: those tables alone reach this.
        BatchKind::Q8_0 if acts.len() > 1 => unsafe {
            q8::q8_0(w, row_bytes, acts, packed, Out::Rows(out))
        },
        // Thirty-two activations at a time, as `forward::matmul` hands the
        // untiled classes theirs: a slice stays in L1 while the rows sweep it.
        _ => {
            let n = acts.len().max(1);
            for first in (0..acts.len()).step_by(ACTS) {
                let last = (first + ACTS).min(acts.len());
                for (row, o) in w.chunks_exact(row_bytes).zip(out.chunks_exact_mut(n)) {
                    let (a, o) = (&acts[first..last], &mut o[first..last]);
                    super::x86_avx2_batch::batch(&super::x86_avx2::AVX2, kind, row, a, o);
                }
            }
        }
    }
}

#[target_feature(enable = "avx2,f16c")]
pub(super) fn q4_k(w: &[u8], row_bytes: usize, acts: &[ActRow], packed: &[i8], mut out: Out) {
    let (len, batch) = (256 * (row_bytes / 144), acts.len());
    // Whole fours of the packed groups; the packing zero-fills a group
    // missing activations, so a four past the batch reads zeros, unused.
    let fours = batch.div_ceil(4) * 4;
    // Every eight rows' blocks first, so each packed group then meets all
    // of them while it is in L2, rather than every eight rows streaming
    // the whole batch.
    // A plain loop: a closure would not inherit the target features.
    let mut all = Vec::new();
    for f in (0..w.len() / row_bytes).step_by(ROWS) {
        all.push(eight(w, row_bytes, f));
    }
    for g0 in (0..fours).step_by(T) {
        for (e, blocks) in all.iter().enumerate() {
            let first = ROWS * e;
            // The four quads of the group meet each block back to back, while
            // the lines of the group for that block are in L1.
            let quads = (fours - g0).min(T) / 4;
            let mut acc = [[_mm256_setzero_ps(); 4]; T / 4];
            for (b, blk) in blocks.iter().enumerate() {
                // SAFETY: eight readable f32 each; no alignment rule.
                let (dw, mw) =
                    unsafe { (_mm256_loadu_ps(blk.dw.as_ptr()), _mm256_loadu_ps(blk.mw.as_ptr())) };
                for (q, quad) in acc.iter_mut().enumerate().take(quads) {
                    let j = g0 + 4 * q;
                    let isum = sums4(blk, packed, (len, j), b);
                    for (i, a) in acts.iter().enumerate().skip(j).take(4) {
                        let (imin, da) = (mins(blk, a, b), _mm256_set1_ps(a.d[b]));
                        // acc += (dw * da) * isum; acc -= (mw * da) * imin: q4_k_step.
                        let c = &mut quad[i - j];
                        *c = _mm256_add_ps(
                            *c,
                            _mm256_mul_ps(_mm256_mul_ps(dw, da), _mm256_cvtepi32_ps(isum[i - j])),
                        );
                        *c = _mm256_sub_ps(
                            *c,
                            _mm256_mul_ps(_mm256_mul_ps(mw, da), _mm256_cvtepi32_ps(imin)),
                        );
                    }
                }
            }
            for (i, c) in acc.iter().flatten().enumerate().take(batch.saturating_sub(g0).min(T)) {
                out.put(first, (g0 + i, batch), *c);
            }
        }
    }
}
