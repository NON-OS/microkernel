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
//! Weight rows for timing kernels: bytes that read as blocks of a format,
//! VNNI tile products for Q8_0: sixteen activations to a register, as the
//! batch is packed (`tiles::pack`), one weight row at a time. vpdpbusd
//! takes an unsigned operand, so the activations go in offset by 128 (1
//! to 255) against the signed weights broadcast four at a time from the
//! row, and 128 times the sum of the block weights of the row comes back
//! out: a lane sums 32 products of at most 255 x 128, exact in i32, and
//! the difference is the row kernel sum. Each lane then adds
//! `fold::q8_0_term` block by block, so each output has the bits of the
//! row kernels.

use super::super::batch::ActRow;
use super::super::tiles::TILE_ROWS as T;
use super::super::x86_amx_rows::{per_act, plus, Acc};
use super::super::x86_out::Out;
use crate::quant::q8_0;
use alloc::vec::Vec;
use core::arch::x86_64::*;

/// Each row and block: the sum of the 32 weights, and the multiplier.
#[target_feature(enable = "avx2")]
fn facts(w: &[u8], row_bytes: usize) -> Vec<(i32, f32)> {
    let mut out = Vec::with_capacity(w.len() / 34);
    let (ones8, ones16) = (_mm256_set1_epi8(1), _mm256_set1_epi16(1));
    for blk in w.chunks_exact(row_bytes).flat_map(|r| r.chunks_exact(34)) {
        let v = super::super::x86::load256(&blk[2..]);
        let sums = _mm256_madd_epi16(_mm256_maddubs_epi16(ones8, v), ones16);
        out.push((super::super::x86::hsum256(sums), q8_0::scale(blk)));
    }
    out
}

/// Whole tiles of sixteen Q8_0 rows against the packed batch;
/// `Kernels::rows` checked the lengths and that `packed` is the batch.
#[target_feature(enable = "avx512f,avx512bw,avx512vnni,avx2,f16c")]
pub(super) fn q8_0(w: &[u8], row_bytes: usize, acts: &[ActRow], packed: &[i8], mut out: Out) {
    let blocks = row_bytes / 34;
    let (len, tiles) = (32 * blocks, w.len() / row_bytes / T);
    let facts = facts(w, row_bytes);
    let flip = _mm512_set1_epi8(-128);
    for (g, group) in acts.chunks(T).enumerate() {
        for t in 0..tiles {
            let mut acc: Acc = [_mm512_setzero_ps(); T];
            for b in 0..blocks {
                let mut steps = [_mm512_setzero_si512(); 8];
                for (s, step) in steps.iter_mut().enumerate() {
                    let at = T * g * len + 4 * T * (8 * b + s);
                    let v = &packed[at..at + 64];
                    // SAFETY: `v` is 64 readable bytes; no alignment rule.
                    let a = unsafe { _mm512_loadu_si512(v.as_ptr().cast()) };
                    *step = _mm512_xor_si512(a, flip);
                }
                let da = per_act(group, |a| a.d[b]);
                for (m, row) in acc.iter_mut().enumerate() {
                    let r = T * t + m;
                    let blk = &w[r * row_bytes + 34 * b + 2..][..32];
                    let mut isum = _mm512_setzero_si512();
                    for (s, step) in steps.iter().enumerate() {
                        let four = i32::from_le_bytes([
                            blk[4 * s],
                            blk[4 * s + 1],
                            blk[4 * s + 2],
                            blk[4 * s + 3],
                        ]);
                        isum = _mm512_dpbusd_epi32(isum, *step, _mm512_set1_epi32(four));
                    }
                    let (sum, dw) = facts[r * blocks + b];
                    let isum = _mm512_sub_epi32(isum, _mm512_set1_epi32(128 * sum));
                    *row = plus(*row, isum, dw, da);
                }
            }
            out.tile(&acc, (g, group.len(), acts.len()), t);
        }
    }
}
