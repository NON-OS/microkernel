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
//! AVX-512BW tile products for Q6_K: sixteen weight rows in a zmm step
//! (`pack`), met by four activations at a time, each
//! lane doing what lane r of the AVX2 pass (`x86_avx2_tile_q6`) does for
//! its row: two steps added in i16, one vpmaddwd by the scale of their
//! sixteen values, the 32 the values carry taken back out against the
//! group sums, and row r folding its block terms in `fold::q6_k_step`
//! order. The products are exact integers, so the bits are the AVX2 ones.

use super::batch::ActRow;
use super::tiles::TILE_ROWS as T;
use super::x86_avx2_out::Out;
use crate::quant::q6_k;
use core::arch::x86_64::*;
use pack::{sixteen, Wide, ROWS};

#[path = "x86_avx512_tile_q6_pack.rs"]
mod pack;

/// Activations that share each weight step load (a divisor of 16).
const J: usize = 4;

/// The 32 i16 at `p` as one register.
#[target_feature(enable = "avx512f")]
fn load(p: &[i16; 32]) -> __m512i {
    // SAFETY: 32 i16 are 64 readable bytes; no alignment rule.
    unsafe { _mm512_loadu_si512(p.as_ptr().cast()) }
}

/// `J` activations' block sums, offset taken out, row r in lane r.
#[target_feature(enable = "avx512f,avx512bw")]
fn sums(
    blk: &Wide,
    packed: &[i8],
    acts: &[ActRow],
    (len, j, b): (usize, usize, usize),
) -> [__m512i; J] {
    let base = T * (j / T) * len + 4 * (j % T);
    let mut isum = [_mm512_setzero_si512(); J];
    for g in 0..16 {
        let sc = load(&blk.scales[g]);
        for half in 0..2 {
            let mut sum16 = [_mm512_setzero_si512(); J];
            for t in 0..2 {
                let step = 4 * g + 2 * half + t;
                let four = &packed[base + 4 * T * (64 * b + step)..][..4 * J];
                // SAFETY: a step is 64 readable bytes; no alignment rule.
                let wv = unsafe { _mm512_loadu_si512(blk.steps[step].as_ptr().cast()) };
                for (i, sum) in sum16.iter_mut().enumerate() {
                    // SAFETY: `four` holds J activations, four bytes each;
                    // the read has no alignment rule.
                    let x = unsafe { four.as_ptr().add(4 * i).cast::<i32>().read_unaligned() };
                    *sum = _mm512_add_epi16(*sum, _mm512_maddubs_epi16(wv, _mm512_set1_epi32(x)));
                }
            }
            for (acc, sum) in isum.iter_mut().zip(sum16) {
                *acc = _mm512_add_epi32(*acc, _mm512_madd_epi16(sum, sc));
            }
        }
    }
    for (i, acc) in isum.iter_mut().enumerate() {
        let Some(a) = acts.get(j + i) else { break };
        let s = &a.bsums[16 * b..16 * b + 16];
        let mut off = _mm512_setzero_si512();
        for (k, pair) in blk.pairs.iter().enumerate() {
            let two = (s[2 * k] as u16 as u32) | (s[2 * k + 1] as u16 as u32) << 16;
            off =
                _mm512_add_epi32(off, _mm512_madd_epi16(load(pair), _mm512_set1_epi32(two as i32)));
        }
        *acc = _mm512_sub_epi32(*acc, _mm512_slli_epi32::<5>(off));
    }
    isum
}

/// Lanes 8..16 of `v`, as a 256-bit register.
#[target_feature(enable = "avx512f")]
pub(super) fn high(v: __m512) -> __m256 {
    _mm256_castpd_ps(_mm512_extractf64x4_pd::<1>(_mm512_castps_pd(v)))
}

/// Whole tiles of Q6_K rows against the packed batch; `Kernels::rows`
/// checked the lengths.
#[target_feature(enable = "avx512f,avx512bw,avx2,f16c")]
pub(super) fn q6_k(w: &[u8], row_bytes: usize, acts: &[ActRow], packed: &[i8], mut out: Out) {
    let (len, batch) = (256 * (row_bytes / q6_k::BLOCK), acts.len());
    for first in (0..w.len() / row_bytes).step_by(ROWS) {
        let blocks = sixteen(w, row_bytes, first);
        for j in (0..batch.div_ceil(J) * J).step_by(J) {
            let mut acc = [_mm512_setzero_ps(); J];
            for (b, blk) in blocks.iter().enumerate() {
                let isum = sums(blk, packed, acts, (len, j, b));
                // SAFETY: sixteen readable f32; no alignment rule.
                let dw = unsafe { _mm512_loadu_ps(blk.dw.as_ptr()) };
                for (i, a) in acts.iter().enumerate().skip(j).take(J) {
                    // acc += (dw * da) * isum: q6_k_step.
                    let t = _mm512_mul_ps(
                        _mm512_mul_ps(dw, _mm512_set1_ps(a.d[b])),
                        _mm512_cvtepi32_ps(isum[i - j]),
                    );
                    acc[i - j] = _mm512_add_ps(acc[i - j], t);
                }
            }
            for (i, c) in acc.iter().enumerate().take(batch.saturating_sub(j).min(J)) {
                out.put(first, (j + i, batch), _mm512_castps512_ps256(*c));
                out.put(first + 8, (j + i, batch), high(*c));
            }
        }
    }
}
