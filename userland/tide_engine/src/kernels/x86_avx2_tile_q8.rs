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
//! AVX2 tile products for Q8_0: eight weight rows to a register, the four
//! values of row r in a step in 32-bit lane r, met by four activations at a
//! time, each broadcast a step. The weights are signed, so a step takes
//! their magnitudes against the activation with their signs (vpsignb), as
//! the row kernel does: a pair of products is at most 2 x 128 x 127, under
//! 2^15, and vpmaddwd by ones takes each step into i32, exact. Lane r then
//! adds `fold::q8_0_term` for row r block by block, so each output has the
//! bits of the row kernels.

use super::super::batch::ActRow;
use super::super::tiles::TILE_ROWS as T;
use super::super::x86::load256;
use super::super::x86_attend_sum::transpose;
use super::super::x86_avx2_out::Out;
use crate::quant::q8_0;
use alloc::vec::Vec;
use core::arch::x86_64::*;

const ROWS: usize = 8;
/// Activations that share each weight step load (a divisor of 16).
const J: usize = 4;

/// One block of eight rows: each step the signed values and their
/// magnitudes, row r in lane r, then the rows' multipliers.
struct Block {
    signed: [__m256i; 8],
    size: [__m256i; 8],
    dw: [f32; ROWS],
}

/// Rows `first..first + 8` of `w`, block by block.
#[target_feature(enable = "avx2")]
fn eight(w: &[u8], row_bytes: usize, first: usize) -> Vec<Block> {
    let blocks = row_bytes / 34;
    let mut out = Vec::with_capacity(blocks);
    for b in 0..blocks {
        let mut v = [_mm256_setzero_ps(); ROWS];
        let mut dw = [0f32; ROWS];
        for (r, x) in v.iter_mut().enumerate() {
            let src = &w[(first + r) * row_bytes + 34 * b..][..34];
            *x = _mm256_castsi256_ps(load256(&src[2..]));
            dw[r] = q8_0::scale(src);
        }
        let (mut signed, mut size) = ([_mm256_setzero_si256(); 8], [_mm256_setzero_si256(); 8]);
        for (t, step) in transpose(v).into_iter().enumerate() {
            signed[t] = _mm256_castps_si256(step);
            size[t] = _mm256_abs_epi8(signed[t]);
        }
        out.push(Block { signed, size, dw });
    }
    out
}

/// `J` activations' sums against block `b`, row r in lane r.
#[target_feature(enable = "avx2")]
fn sums(blk: &Block, packed: &[i8], (len, j, b): (usize, usize, usize)) -> [__m256i; J] {
    let base = T * (j / T) * len + 4 * (j % T);
    let ones = _mm256_set1_epi16(1);
    let mut isum = [_mm256_setzero_si256(); J];
    for t in 0..8 {
        let four = &packed[base + 4 * T * (8 * b + t)..][..4 * J];
        for (i, sum) in isum.iter_mut().enumerate() {
            // SAFETY: `four` holds J activations, four bytes each; the read
            // has no alignment rule.
            let x = unsafe { four.as_ptr().add(4 * i).cast::<i32>().read_unaligned() };
            let a = _mm256_sign_epi8(_mm256_set1_epi32(x), blk.signed[t]);
            let pairs = _mm256_maddubs_epi16(blk.size[t], a);
            *sum = _mm256_add_epi32(*sum, _mm256_madd_epi16(pairs, ones));
        }
    }
    isum
}

/// Whole tiles of Q8_0 rows against the packed batch; `Kernels::rows`
/// checked the lengths.
#[target_feature(enable = "avx2,f16c")]
pub(super) fn q8_0(w: &[u8], row_bytes: usize, acts: &[ActRow], packed: &[i8], mut out: Out) {
    let (len, batch) = (32 * (row_bytes / 34), acts.len());
    for first in (0..w.len() / row_bytes).step_by(ROWS) {
        let blocks = eight(w, row_bytes, first);
        for j in (0..batch.div_ceil(J) * J).step_by(J) {
            let mut acc = [_mm256_setzero_ps(); J];
            for (b, blk) in blocks.iter().enumerate() {
                let isum = sums(blk, packed, (len, j, b));
                // SAFETY: eight readable f32; no alignment rule.
                let dw = unsafe { _mm256_loadu_ps(blk.dw.as_ptr()) };
                for (i, a) in acts.iter().enumerate().skip(j).take(J) {
                    // acc += isum * (dw * da): q8_0_term, in block order.
                    let s = _mm256_mul_ps(dw, _mm256_set1_ps(a.d[b]));
                    acc[i - j] = _mm256_add_ps(
                        acc[i - j],
                        _mm256_mul_ps(_mm256_cvtepi32_ps(isum[i - j]), s),
                    );
                }
            }
            for (i, c) in acc.iter().enumerate().take(batch.saturating_sub(j).min(J)) {
                out.put(first, (j + i, batch), *c);
            }
        }
    }
}
