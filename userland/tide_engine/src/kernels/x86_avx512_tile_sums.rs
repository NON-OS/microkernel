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
//! The AVX-512BW tile pass blocks and integer sums: sixteen Q4_K rows a
//! 512-bit register, row r four values of a step in 32-bit lane r, so
//! each sum is `x86_avx2_tile_sums`, exact in i32, sixteen lanes at once.

use super::batch::ActRow;
use super::tiles::TILE_ROWS as T;
use crate::quant::q4_k;
use alloc::vec::Vec;
use core::arch::x86_64::*;

/// One block of sixteen rows: steps, scales, minimums and multipliers,
/// row r in lane r (and lanes 2r, 2r + 1 of the i16 runs).
pub(super) struct Wide {
    pub(super) steps: [[u8; 64]; 64],
    pub(super) scales: [[i16; 32]; 8],
    pub(super) mins: [[i16; 32]; 4],
    pub(super) dw: [f32; 16],
    pub(super) mw: [f32; 16],
}

/// Rows `first..first + 16` of `w` (rows `row_bytes` apart), block by
/// block, laid out as `x86_avx2_tile_pack::eight` lays out eight.
pub(super) fn sixteen(w: &[u8], row_bytes: usize, first: usize) -> Vec<Wide> {
    let blocks = row_bytes / q4_k::BLOCK;
    let mut out = Vec::with_capacity(blocks);
    for b in 0..blocks {
        let mut blk = Wide {
            steps: [[0; 64]; 64],
            scales: [[0; 32]; 8],
            mins: [[0; 32]; 4],
            dw: [0.0; 16],
            mw: [0.0; 16],
        };
        for r in 0..16 {
            let src = &w[(first + r) * row_bytes + q4_k::BLOCK * b..][..q4_k::BLOCK];
            let (sc, mn) = q4_k::scales_mins(&src[4..16]);
            (blk.dw[r], blk.mw[r]) = q4_k::multipliers(src);
            // Sub-block s is run s / 2 low nibbles (s even) or high ones.
            for s in 0..8 {
                let run = &src[16 + 32 * (s / 2)..][..32];
                let shift = 4 * (s % 2);
                for t in 0..8 {
                    for v in 0..4 {
                        blk.steps[8 * s + t][4 * r + v] = (run[4 * t + v] >> shift) & 0x0f;
                    }
                }
                blk.scales[s][2 * r] = sc[s] as i16;
                blk.scales[s][2 * r + 1] = sc[s] as i16;
            }
            for k in 0..4 {
                blk.mins[k][2 * r] = mn[2 * k] as i16;
                blk.mins[k][2 * r + 1] = mn[2 * k + 1] as i16;
            }
        }
        out.push(blk);
    }
    out
}

/// Four activations' (`j..j + 4`, one group) scaled sums against block
/// `b` of sixteen rows; row r in lane r.
#[target_feature(enable = "avx512f,avx512bw")]
pub(super) fn sums4(blk: &Wide, packed: &[i8], (len, j): (usize, usize), b: usize) -> [__m512i; 4] {
    let base = T * (j / T) * len + 4 * (j % T);
    let mut isum = [_mm512_setzero_si512(); 4];
    for s in 0..8 {
        let mut sum16 = [_mm512_setzero_si512(); 4];
        for t in 0..8 {
            let at = base + 4 * T * (64 * b + 8 * s + t);
            let four = &packed[at..at + 16];
            // SAFETY: a step is 64 readable bytes; no alignment rule.
            let wv = unsafe { _mm512_loadu_si512(blk.steps[8 * s + t].as_ptr().cast()) };
            for (i, sum) in sum16.iter_mut().enumerate() {
                // SAFETY: `four` holds the four activations' four bytes
                // each, sixteen readable bytes; the read has no alignment rule.
                let x = unsafe { four.as_ptr().add(4 * i).cast::<i32>().read_unaligned() };
                *sum = _mm512_add_epi16(*sum, _mm512_maddubs_epi16(wv, _mm512_set1_epi32(x)));
            }
        }
        // SAFETY: thirty-two readable i16; no alignment rule.
        let sc = unsafe { _mm512_loadu_si512(blk.scales[s].as_ptr().cast()) };
        for (acc, sum) in isum.iter_mut().zip(sum16) {
            *acc = _mm512_add_epi32(*acc, _mm512_madd_epi16(sum, sc));
        }
    }
    isum
}

/// Activation `a` minimums' sums against block `b`: row r in lane r.
#[target_feature(enable = "avx512f,avx512bw")]
pub(super) fn mins(blk: &Wide, a: &ActRow, b: usize) -> __m512i {
    let g = &a.bsums[16 * b..16 * b + 16];
    let mut imin = _mm512_setzero_si512();
    for k in 0..4 {
        // Sub-blocks 2k and 2k + 1 activation sums, as an i16 pair.
        let lo = (g[4 * k] + g[4 * k + 1]) as u16 as u32;
        let hi = (g[4 * k + 2] + g[4 * k + 3]) as u16 as u32;
        // SAFETY: thirty-two readable i16; no alignment rule.
        let mn = unsafe { _mm512_loadu_si512(blk.mins[k].as_ptr().cast()) };
        imin = _mm512_add_epi32(
            imin,
            _mm512_madd_epi16(mn, _mm512_set1_epi32((lo | hi << 16) as i32)),
        );
    }
    imin
}
