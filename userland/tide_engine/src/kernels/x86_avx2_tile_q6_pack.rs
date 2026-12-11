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
//! The weights of the Q6_K tile pass of AVX2: eight rows of a block packed a
//! step to a register, their scales laid out for vpmaddwd.

use super::x86::load256;
use super::x86_attend_sum::transpose;
use crate::quant::q6_k;
use alloc::vec::Vec;
use core::arch::x86_64::*;

pub(super) const ROWS: usize = 8;

pub(super) struct Block {
    pub(super) steps: [[u8; 32]; 64],
    /// The scale of Group g, row r in lanes 2r and 2r + 1.
    pub(super) scales: [[i16; 16]; 16],
    /// Groups 2k and 2k + 1 scales, the pair of row r in lanes 2r, 2r + 1.
    pub(super) pairs: [[i16; 16]; 8],
    pub(super) dw: [f32; ROWS],
}

/// Rows `first..first + 8` of `w` (rows `row_bytes` apart), block by
/// block: value v of row r, plus 32, in byte 4r + v % 4 of step v / 4.
/// Each row unpacks to eight runs of 32 values, and run k of the eight
/// rows, transposed as 32-bit words, is steps 8k to 8k + 7.
#[target_feature(enable = "avx2")]
pub(super) fn eight(w: &[u8], row_bytes: usize, first: usize) -> Vec<Block> {
    let blocks = row_bytes / q6_k::BLOCK;
    let mut out = Vec::with_capacity(blocks);
    for b in 0..blocks {
        let mut blk = Block {
            steps: [[0; 32]; 64],
            scales: [[0; 16]; 16],
            pairs: [[0; 16]; 8],
            dw: [0.0; ROWS],
        };
        let mut runs = [[_mm256_setzero_si256(); 8]; ROWS];
        for (r, run) in runs.iter_mut().enumerate() {
            let src = &w[(first + r) * row_bytes + q6_k::BLOCK * b..][..q6_k::BLOCK];
            *run = unpacked(src);
            for g in 0..16 {
                let sc = src[192 + g] as i8 as i16;
                blk.scales[g][2 * r] = sc;
                blk.scales[g][2 * r + 1] = sc;
                blk.pairs[g / 2][2 * r + g % 2] = sc;
            }
            blk.dw[r] = q6_k::multiplier(src);
        }
        for k in 0..8 {
            let mut v = [_mm256_setzero_ps(); ROWS];
            for (x, run) in v.iter_mut().zip(&runs) {
                *x = _mm256_castsi256_ps(run[k]);
            }
            for (t, step) in transpose(v).iter().enumerate() {
                let at = blk.steps[8 * k + t].as_mut_ptr();
                // SAFETY: one step, 32 writable bytes; no alignment rule.
                unsafe { _mm256_storeu_ps(at.cast(), *step) };
            }
        }
        out.push(blk);
    }
    out
}

/// The 256 values of one block, each plus 32 (0 to 63), in `q6_k::unpack`
/// order, 32 to a register.
#[target_feature(enable = "avx2")]
pub(super) fn unpacked(src: &[u8]) -> [__m256i; 8] {
    let low = _mm256_set1_epi8(0x0f);
    let two = _mm256_set1_epi8(0x03);
    let mut q = [_mm256_setzero_si256(); 8];
    for h in 0..2 {
        let ql0 = load256(&src[64 * h..]);
        let ql1 = load256(&src[64 * h + 32..]);
        let qh = load256(&src[128 + 32 * h..]);
        // The epi16 shifts carry bits across bytes; the masks drop them,
        // and a 2-bit field shifted left by 4 stays inside its byte.
        let h0 = _mm256_slli_epi16::<4>(_mm256_and_si256(qh, two));
        let h2 = _mm256_slli_epi16::<2>(_mm256_and_si256(qh, _mm256_slli_epi16::<2>(two)));
        let h4 = _mm256_and_si256(qh, _mm256_slli_epi16::<4>(two));
        let h6 = _mm256_and_si256(_mm256_srli_epi16::<2>(qh), _mm256_slli_epi16::<4>(two));
        let l0 = _mm256_and_si256(ql0, low);
        let l1 = _mm256_and_si256(ql1, low);
        let n0 = _mm256_and_si256(_mm256_srli_epi16::<4>(ql0), low);
        let n1 = _mm256_and_si256(_mm256_srli_epi16::<4>(ql1), low);
        q[4 * h] = _mm256_or_si256(l0, h0);
        q[4 * h + 1] = _mm256_or_si256(l1, h2);
        q[4 * h + 2] = _mm256_or_si256(n0, h4);
        q[4 * h + 3] = _mm256_or_si256(n1, h6);
    }
    q
}
