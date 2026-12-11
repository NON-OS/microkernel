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
//! The tile pass of AVX2 for Q6_K, as `x86_avx2_tile` is for Q4_K: eight rows a
//! register, row r four values of a step (each its value plus 32, so
//! 0..63, as the batched kernel takes them) in 32-bit lane r, met by four
//! activations at a time. The i16 lane of a step is two products of at most
//! 63 x 128, so two steps add in i16 before one vpmaddwd scales them by
//! their sixteen values' scale, exact in i32; the 32 the values carry is
//! taken back out as 32 times the scales against the group sums. Lane r
//! the block term of folds row r in `fold::q6_k_step` order.

use super::batch::ActRow;
use super::tiles::TILE_ROWS as T;
use super::x86_avx2_tile_q6_pack::{eight, Block, ROWS};
use crate::quant::q6_k;
use core::arch::x86_64::*;

/// Activations that share the load of each weight step (a divisor of 16).
const J: usize = 4;

/// `J` activations' block sums, offset taken out, row r in lane r.
#[target_feature(enable = "avx2")]
fn sums(
    blk: &Block,
    packed: &[i8],
    acts: &[ActRow],
    (len, j, b): (usize, usize, usize),
) -> [__m256i; J] {
    let base = T * (j / T) * len + 4 * (j % T);
    let mut isum = [_mm256_setzero_si256(); J];
    for g in 0..16 {
        // SAFETY: sixteen readable i16; no alignment rule.
        let sc = unsafe { _mm256_loadu_si256(blk.scales[g].as_ptr().cast()) };
        for half in 0..2 {
            let mut sum16 = [_mm256_setzero_si256(); J];
            for t in 0..2 {
                let step = 4 * g + 2 * half + t;
                let four = &packed[base + 4 * T * (64 * b + step)..][..4 * J];
                // SAFETY: a step is 32 readable bytes; no alignment rule.
                let wv = unsafe { _mm256_loadu_si256(blk.steps[step].as_ptr().cast()) };
                for (i, sum) in sum16.iter_mut().enumerate() {
                    // SAFETY: `four` holds J activations' four bytes each; the
                    // read has no alignment rule.
                    let x = unsafe { four.as_ptr().add(4 * i).cast::<i32>().read_unaligned() };
                    *sum = _mm256_add_epi16(*sum, _mm256_maddubs_epi16(wv, _mm256_set1_epi32(x)));
                }
            }
            for (acc, sum) in isum.iter_mut().zip(sum16) {
                *acc = _mm256_add_epi32(*acc, _mm256_madd_epi16(sum, sc));
            }
        }
    }
    for (i, acc) in isum.iter_mut().enumerate() {
        let Some(a) = acts.get(j + i) else { break };
        let s = &a.bsums[16 * b..16 * b + 16];
        let mut off = _mm256_setzero_si256();
        for (k, pair) in blk.pairs.iter().enumerate() {
            let two = (s[2 * k] as u16 as u32) | (s[2 * k + 1] as u16 as u32) << 16;
            // SAFETY: sixteen readable i16; no alignment rule.
            let p = unsafe { _mm256_loadu_si256(pair.as_ptr().cast()) };
            off = _mm256_add_epi32(off, _mm256_madd_epi16(p, _mm256_set1_epi32(two as i32)));
        }
        *acc = _mm256_sub_epi32(*acc, _mm256_slli_epi32::<5>(off));
    }
    isum
}

/// Whole tiles of Q6_K rows against the packed batch; `Kernels::rows`
/// checked the lengths.
#[target_feature(enable = "avx2,f16c")]
pub(super) fn q6_k(w: &[u8], row_bytes: usize, acts: &[ActRow], packed: &[i8], out: &mut [f32]) {
    let (len, batch) = (256 * (row_bytes / q6_k::BLOCK), acts.len());
    for first in (0..w.len() / row_bytes).step_by(ROWS) {
        let blocks = eight(w, row_bytes, first);
        for j in (0..batch.div_ceil(J) * J).step_by(J) {
            let mut acc = [_mm256_setzero_ps(); J];
            for (b, blk) in blocks.iter().enumerate() {
                let isum = sums(blk, packed, acts, (len, j, b));
                // SAFETY: eight readable f32; no alignment rule.
                let dw = unsafe { _mm256_loadu_ps(blk.dw.as_ptr()) };
                for (i, a) in acts.iter().enumerate().skip(j).take(J) {
                    // acc += (dw * da) * isum: q6_k_step.
                    let t = _mm256_mul_ps(
                        _mm256_mul_ps(dw, _mm256_set1_ps(a.d[b])),
                        _mm256_cvtepi32_ps(isum[i - j]),
                    );
                    acc[i - j] = _mm256_add_ps(acc[i - j], t);
                }
            }
            for (i, c) in acc.iter().enumerate().take(batch.saturating_sub(j).min(J)) {
                let mut lanes = [0f32; ROWS];
                // SAFETY: eight writable f32; no alignment rule.
                unsafe { _mm256_storeu_ps(lanes.as_mut_ptr(), *c) };
                for (r, v) in lanes.iter().enumerate() {
                    out[(first + r) * batch + j + i] = *v;
                }
            }
        }
    }
}
