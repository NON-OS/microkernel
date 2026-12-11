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
//! The exact AVX2 integer sums of one Q6_K block, and its values unpacked.
//! The values are 0..63 and unsigned, maddubs' unsigned operand.

use crate::kernels::x86::{hsum256, load256, load256_i8};
use core::arch::x86_64::*;

/// One half of the values of a Q6_K block, as 0..63, in four registers of 32:
/// the low nibbles of the first and second 32 bytes, then the high ones,
/// each with its two high bits from the matching bit pair of `qh`.
#[target_feature(enable = "avx2")]
pub(in crate::kernels) fn q6_k_values(w: &[u8], h: usize) -> [__m256i; 4] {
    let (lo4, two) = (_mm256_set1_epi8(0x0f), _mm256_set1_epi8(0x03));
    let (ql_a, ql_b, qh) =
        (load256(&w[64 * h..]), load256(&w[64 * h + 32..]), load256(&w[128 + 32 * h..]));
    let high = [
        _mm256_and_si256(qh, two),
        _mm256_and_si256(_mm256_srli_epi16::<2>(qh), two),
        _mm256_and_si256(_mm256_srli_epi16::<4>(qh), two),
        _mm256_and_si256(_mm256_srli_epi16::<6>(qh), two),
    ];
    let low = [
        _mm256_and_si256(ql_a, lo4),
        _mm256_and_si256(ql_b, lo4),
        _mm256_and_si256(_mm256_srli_epi16::<4>(ql_a), lo4),
        _mm256_and_si256(_mm256_srli_epi16::<4>(ql_b), lo4),
    ];
    core::array::from_fn(|k| _mm256_or_si256(low[k], _mm256_slli_epi16::<4>(high[k])))
}

/// The values as 0..63, the -32 taken out afterwards through the group
/// sums of the activation: sum((q - 32) a) = sum(q a) - 32 sum(a). The
/// sixteen scales are widened once; each register of values meets group g
/// in its low 128 bits and g + 1 in its high, so one vpshufb of the eight
/// scales of that half gives both.
#[target_feature(enable = "avx2")]
pub(in crate::kernels) fn q6_k_isum(w: &[u8], a: &[i8], bsums: &[i16]) -> i32 {
    let w16 = &w[192..208];
    // SAFETY: `w16` is sixteen readable bytes, and the load has no alignment rule.
    let sc = _mm256_cvtepi8_epi16(unsafe { _mm_loadu_si128(w16.as_ptr().cast()) });
    let eights =
        [_mm256_permute2x128_si256::<0x00>(sc, sc), _mm256_permute2x128_si256::<0x11>(sc, sc)];
    let mut acc = _mm256_setzero_si256();
    for (h, eight) in eights.into_iter().enumerate() {
        for (k, q) in q6_k_values(w, h).into_iter().enumerate() {
            let word = |g: i16| _mm_set1_epi16(((2 * g + 1) << 8) | (2 * g));
            let ctl = _mm256_set_m128i(word(2 * k as i16 + 1), word(2 * k as i16));
            let scale = crate::kernels::x86::shuffle::shuffle_bytes(eight, ctl);
            let pairs = _mm256_maddubs_epi16(q, load256_i8(&a[128 * h + 32 * k..]));
            acc = _mm256_add_epi32(acc, _mm256_madd_epi16(pairs, scale));
        }
    }
    // SAFETY: `bsums[..16]` is sixteen readable i16, as the 256-bit load
    // reads, and the load has no alignment rule.
    let sums = unsafe { _mm256_loadu_si256(bsums[..16].as_ptr().cast()) };
    let offset = _mm256_madd_epi16(sums, sc);
    hsum256(_mm256_sub_epi32(acc, _mm256_slli_epi32::<5>(offset)))
}
