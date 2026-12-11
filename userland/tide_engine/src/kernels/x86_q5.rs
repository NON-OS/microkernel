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
//! Q5_0 rows with AVX2, for every x86 class: a block five-bit values
//! rebuilt in one register (the low nibbles, then each value fifth bit
//! spread to its byte), less 16, and multiplied as Q8_0 are.

use super::fold::fold_q5_0;
use super::x86::{hsum256, load256_i8};
use core::arch::x86_64::*;

/// Byte j is 0x10 where bit j of `qh` is set.
#[target_feature(enable = "avx2")]
fn fifth_bits(qh: u32) -> __m256i {
    let spread = _mm256_shuffle_epi8(
        _mm256_set1_epi32(qh as i32),
        _mm256_set_epi64x(0x0303030303030303, 0x0202020202020202, 0x0101010101010101, 0),
    );
    let bit = _mm256_set1_epi64x(0x8040201008040201u64 as i64);
    let set = _mm256_cmpeq_epi8(_mm256_and_si256(spread, bit), bit);
    _mm256_and_si256(set, _mm256_set1_epi8(0x10))
}

#[target_feature(enable = "avx2")]
fn block(w: &[u8], a: &[i8]) -> i32 {
    let w = &w[..22];
    // SAFETY: `w[6..22]` is 16 readable bytes; the load has no alignment rule.
    let nibbles = unsafe { _mm_loadu_si128(w[6..].as_ptr().cast()) };
    let mask = _mm_set1_epi8(0x0f);
    let low = _mm_and_si128(nibbles, mask);
    let high = _mm_and_si128(_mm_srli_epi16::<4>(nibbles), mask);
    let qh = u32::from_le_bytes([w[2], w[3], w[4], w[5]]);
    let five = _mm256_or_si256(_mm256_set_m128i(high, low), fifth_bits(qh));
    let q = _mm256_sub_epi8(five, _mm256_set1_epi8(16));
    let aq = load256_i8(a);
    let pairs = _mm256_maddubs_epi16(_mm256_sign_epi8(q, q), _mm256_sign_epi8(aq, q));
    hsum256(_mm256_madd_epi16(pairs, _mm256_set1_epi16(1)))
}

#[target_feature(enable = "avx2")]
fn q5_0_simd(row: &[u8], d: &[f32], qs: &[i8]) -> f32 {
    fold_q5_0!(row, d, qs, |w, a| block(w, a))
}

pub(super) fn q5_0_row(row: &[u8], d: &[f32], qs: &[i8]) -> f32 {
    // SAFETY: reached only through the x86 tables, which `kernels` hands
    // out once CPUID shows AVX2.
    unsafe { q5_0_simd(row, d, qs) }
}
