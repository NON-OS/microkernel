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
//! The integer sums of the Q4_K tile pass of AVX2, exact in i32: four
//! activations' scaled sums against a block of eight rows, a sub-block
//! steps added in i16 (each lane two products of at most 15 x 128, so
//! eight steps stay under 2^15) and scaled by one vpmaddwd; and an
//! activation minimums' sums from its group sums. Row r in lane r.

use super::batch::ActRow;
use super::tiles::TILE_ROWS as T;
use super::x86_avx2_tile_pack::Block;
use core::arch::x86_64::*;

/// Four activations' (`j..j + 4`, one group) scaled sums against block
/// `b` of eight rows, each weight step loaded once for the four; row r in
/// lane r.
#[target_feature(enable = "avx2")]
pub(super) fn sums4(
    blk: &Block,
    packed: &[i8],
    (len, j): (usize, usize),
    b: usize,
) -> [__m256i; 4] {
    let base = T * (j / T) * len + 4 * (j % T);
    let mut isum = [_mm256_setzero_si256(); 4];
    for s in 0..8 {
        let mut sum16 = [_mm256_setzero_si256(); 4];
        for t in 0..8 {
            let at = base + 4 * T * (64 * b + 8 * s + t);
            let four = &packed[at..at + 16];
            // SAFETY: a step is 32 readable bytes; no alignment rule.
            let wv = unsafe { _mm256_loadu_si256(blk.steps[8 * s + t].as_ptr().cast()) };
            for (i, sum) in sum16.iter_mut().enumerate() {
                // SAFETY: `four` holds the four activations' four bytes
                // each, sixteen readable bytes; the read has no alignment rule.
                let x = unsafe { four.as_ptr().add(4 * i).cast::<i32>().read_unaligned() };
                *sum = _mm256_add_epi16(*sum, _mm256_maddubs_epi16(wv, _mm256_set1_epi32(x)));
            }
        }
        // SAFETY: sixteen readable i16; no alignment rule.
        let sc = unsafe { _mm256_loadu_si256(blk.scales[s].as_ptr().cast()) };
        for (acc, sum) in isum.iter_mut().zip(sum16) {
            *acc = _mm256_add_epi32(*acc, _mm256_madd_epi16(sum, sc));
        }
    }
    isum
}

/// Activation `a` minimums' sums against block `b`: row r in lane r.
#[target_feature(enable = "avx2")]
pub(super) fn mins(blk: &Block, a: &ActRow, b: usize) -> __m256i {
    let g = &a.bsums[16 * b..16 * b + 16];
    let mut imin = _mm256_setzero_si256();
    for k in 0..4 {
        // Sub-blocks 2k and 2k + 1 activation sums, as an i16 pair.
        let lo = (g[4 * k] + g[4 * k + 1]) as u16 as u32;
        let hi = (g[4 * k + 2] + g[4 * k + 3]) as u16 as u32;
        // SAFETY: sixteen readable i16; no alignment rule.
        let mn = unsafe { _mm256_loadu_si256(blk.mins[k].as_ptr().cast()) };
        imin = _mm256_add_epi32(
            imin,
            _mm256_madd_epi16(mn, _mm256_set1_epi32((lo | hi << 16) as i32)),
        );
    }
    imin
}
