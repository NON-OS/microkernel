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
//! One Q4_K block hi and lo runs (`x86_amx_split`) by table lookup: a
//! sub-block scale is 8 hi + lo with hi and lo in 0..=7, and a value is a
//! nibble, so each product is entry q of the sixteen multiples of hi (or
//! lo), which vpshufb looks up 32 values at a time.

use crate::quant::q4_k;
use core::arch::x86_64::*;
use core::mem::MaybeUninit;

/// Row k: k times 0..=15, each at most 105.
static TIMES: [[u8; 16]; 8] = {
    let mut t = [[0u8; 16]; 8];
    let mut k = 0;
    while k < 8 {
        let mut q = 0;
        while q < 16 {
            t[k][q] = (k * q) as u8;
            q += 1;
        }
        k += 1;
    }
    t
};

/// The table of multiples of `k`, in both 128-bit halves.
#[target_feature(enable = "avx2")]
fn times(k: u8) -> __m256i {
    let row = &TIMES[(k & 7) as usize];
    let half = i128::from_le_bytes(*row);
    let (lo, hi) = (half as i64, (half >> 64) as i64);
    _mm256_set_epi64x(hi, lo, hi, lo)
}

/// Block `blk` 256 values times their sub-blocks' hi scales into `hi`
/// and times their lo scales into `lo`, in `q4_k::unpack` order: every
/// one of the 256 bytes of each, so they need not be written before.
#[target_feature(enable = "avx2")]
pub(super) fn split_block(blk: &[u8], hi: &mut [MaybeUninit<i8>], lo: &mut [MaybeUninit<i8>]) {
    let (sc, _) = q4_k::scales_mins(&blk[4..16]);
    let (hi, lo) = (&mut hi[..256], &mut lo[..256]);
    let mask = _mm256_set1_epi8(0x0f);
    for c in 0..4 {
        let bytes = super::x86::load256(&blk[16 + 32 * c..]);
        let low = _mm256_and_si256(bytes, mask);
        let high = _mm256_and_si256(_mm256_srli_epi16::<4>(bytes), mask);
        for (half, q) in [low, high].into_iter().enumerate() {
            let (s, at) = (sc[2 * c + half], 64 * c + 32 * half);
            let h = _mm256_shuffle_epi8(times(s >> 3), q);
            let l = _mm256_shuffle_epi8(times(s & 7), q);
            // SAFETY: `at + 32 <= 256`, so each store writes 32 bytes
            // inside its run; the stores have no alignment rule.
            unsafe {
                _mm256_storeu_si256(hi[at..at + 32].as_mut_ptr().cast(), h);
                _mm256_storeu_si256(lo[at..at + 32].as_mut_ptr().cast(), l);
            }
        }
    }
}

/// Block `blk` 256 nibbles into `out`, in `q4_k::unpack` order.
#[target_feature(enable = "avx2")]
pub(super) fn nibbles(blk: &[u8], out: &mut [u8]) {
    let out = &mut out[..256];
    let mask = _mm256_set1_epi8(0x0f);
    for c in 0..4 {
        let bytes = super::x86::load256(&blk[16 + 32 * c..]);
        let low = _mm256_and_si256(bytes, mask);
        let high = _mm256_and_si256(_mm256_srli_epi16::<4>(bytes), mask);
        // SAFETY: `64 c + 64 <= 256`, so each store writes 32 bytes inside
        // `out`; the stores have no alignment rule.
        unsafe {
            _mm256_storeu_si256(out[64 * c..64 * c + 32].as_mut_ptr().cast(), low);
            _mm256_storeu_si256(out[64 * c + 32..64 * c + 64].as_mut_ptr().cast(), high);
        }
    }
}
