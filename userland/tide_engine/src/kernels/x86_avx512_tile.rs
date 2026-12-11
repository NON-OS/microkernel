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
//! The tile pass of the AVX-512BW table: Q4_K sixteen rows a 512-bit register
//! (`x86_avx512_tile_sums`), folded lane by lane in `fold::q4_k_step`
//! order as AVX2 eight-row pass folds, so each output has the bits of
//! the row kernels; Q6_K has its own sixteen-row pass (`x86_avx512_tile_q6`)
//! and Q8_0 takes the AVX2 path (`x86_avx2_tile`).

use super::batch::{ActRow, BatchKind};
use super::by_act::ByAct;
use super::tiles::TILE_ROWS as T;
use super::x86_avx2_out::Out;
use super::x86_avx512_tile_pack::sixteen;
use super::x86_avx512_tile_q6::{high, q6_k as q6};
use super::x86_avx512_tile_sums::{mins, sums4};
use alloc::vec::Vec;
use core::arch::x86_64::*;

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
        // SAFETY: reached only through the AVX-512BW table, which `kernels`
        // hands out once CPUID shows AVX-512F and BW, AVX2 and F16C.
        BatchKind::Q4K => unsafe { q4_k(w, row_bytes, acts, packed, Out::Rows(out)) },
        // SAFETY: as Q4_K. A single activation keeps the row kernel, as on AVX2.
        BatchKind::Q6K if acts.len() > 1 => unsafe {
            q6(w, row_bytes, acts, packed, Out::Rows(out))
        },
        _ => super::x86_avx2_tile::rows(kind, w, row_bytes, acts, packed, out),
    }
}

/// The whole tiles of the table written activation by activation into `out`
/// from weight row `first`; `Kernels::rows_by_act` checked the lengths,
/// and its caller promised those weight rows of `out` are those of this call.
pub(super) fn rows_by_act(
    kind: BatchKind,
    w: &[u8],
    row_bytes: usize,
    acts: &[ActRow],
    packed: &[i8],
    out: &ByAct,
    first: usize,
) -> bool {
    match kind {
        // SAFETY: as in `rows`: the AVX-512BW table alone reaches this.
        BatchKind::Q4K => unsafe { q4_k(w, row_bytes, acts, packed, Out::Acts(out, first)) },
        // SAFETY: as in `rows`: the AVX-512BW table alone reaches this.
        BatchKind::Q6K if acts.len() > 1 => unsafe {
            q6(w, row_bytes, acts, packed, Out::Acts(out, first))
        },
        _ => return super::x86_avx2_out::rows_by_act(kind, w, row_bytes, acts, packed, out, first),
    }
    true
}

#[target_feature(enable = "avx512f,avx512bw,avx2,f16c")]
fn q4_k(w: &[u8], row_bytes: usize, acts: &[ActRow], packed: &[i8], mut out: Out) {
    let (len, batch) = (256 * (row_bytes / 144), acts.len());
    // Whole fours of the packed groups; the packing zero-fills a group
    // missing activations, so a four past the batch reads zeros, unused.
    let fours = batch.div_ceil(4) * 4;
    // Every sixteen rows' blocks first, so each packed group then meets all
    // of them while it is in L2.
    // A plain loop: a closure would not inherit the target features.
    let mut all = Vec::new();
    for f in (0..w.len() / row_bytes).step_by(T) {
        all.push(sixteen(w, row_bytes, f));
    }
    for g0 in (0..fours).step_by(T) {
        for (e, blocks) in all.iter().enumerate() {
            let quads = (fours - g0).min(T) / 4;
            let mut acc = [[_mm512_setzero_ps(); 4]; T / 4];
            for (b, blk) in blocks.iter().enumerate() {
                // SAFETY: sixteen readable f32 each; no alignment rule.
                let (dw, mw) =
                    unsafe { (_mm512_loadu_ps(blk.dw.as_ptr()), _mm512_loadu_ps(blk.mw.as_ptr())) };
                for (q, quad) in acc.iter_mut().enumerate().take(quads) {
                    let j = g0 + 4 * q;
                    let isum = sums4(blk, packed, (len, j), b);
                    for (i, a) in acts.iter().enumerate().skip(j).take(4) {
                        let (imin, da) = (mins(blk, a, b), _mm512_set1_ps(a.d[b]));
                        // acc += (dw * da) * isum; acc -= (mw * da) * imin: q4_k_step.
                        let c = &mut quad[i - j];
                        *c = _mm512_add_ps(
                            *c,
                            _mm512_mul_ps(_mm512_mul_ps(dw, da), _mm512_cvtepi32_ps(isum[i - j])),
                        );
                        *c = _mm512_sub_ps(
                            *c,
                            _mm512_mul_ps(_mm512_mul_ps(mw, da), _mm512_cvtepi32_ps(imin)),
                        );
                    }
                }
            }
            for (i, c) in acc.iter().flatten().enumerate().take(batch.saturating_sub(g0).min(T)) {
                out.put(T * e, (g0 + i, batch), _mm512_castps512_ps256(*c));
                out.put(T * e + 8, (g0 + i, batch), high(*c));
            }
        }
    }
}
