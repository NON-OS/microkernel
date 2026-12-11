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
//! AVX2 exact integer sums of one block. Signed bytes are multiplied with
//! maddubs, which takes one unsigned operand: Q8_0 moves the weight sign
//! onto the activation, and the K-quants' values are unsigned already. No
//! pair sum can saturate: a weight is at most 128 in magnitude and an
//! activation at most 127.

use super::x86::{hsum256, load256, load256_i8};
use crate::quant::q4_k;
use core::arch::x86_64::*;

/// One block products as eight lanes of i32, not yet summed.
#[target_feature(enable = "avx2")]
pub(super) fn q8_0_lanes(w: &[u8], a: &[i8]) -> __m256i {
    let (wq, aq) = (load256(&w[2..]), load256_i8(a));
    let pairs = _mm256_maddubs_epi16(_mm256_sign_epi8(wq, wq), _mm256_sign_epi8(aq, wq));
    _mm256_madd_epi16(pairs, _mm256_set1_epi16(1))
}

/// Eight blocks' lanes summed, the sum of lane j holding block j.
#[target_feature(enable = "avx2")]
pub(super) fn sum8(s: [__m256i; 8]) -> __m256i {
    let lo = _mm256_hadd_epi32(_mm256_hadd_epi32(s[0], s[1]), _mm256_hadd_epi32(s[2], s[3]));
    let hi = _mm256_hadd_epi32(_mm256_hadd_epi32(s[4], s[5]), _mm256_hadd_epi32(s[6], s[7]));
    // Each 128-bit half now holds half of the sum of each block: add the halves.
    let first = _mm256_permute2x128_si256::<0x20>(lo, hi);
    let second = _mm256_permute2x128_si256::<0x31>(lo, hi);
    _mm256_add_epi32(first, second)
}

#[target_feature(enable = "avx2")]
pub(super) fn q4_k_isums(w: &[u8], a: &[i8], bsums: &[i16]) -> (i32, i32) {
    let (sc, mn) = q4_k::scales_mins(&w[4..16]);
    // The eight scales as i16 in both 128-bit halves: one vpshufb spreads
    // the scale of group s to every lane (`x86::shuffle` keeps it one).
    let eight = _mm_cvtepu8_epi16(_mm_cvtsi64_si128(i64::from_le_bytes(sc)));
    let scales = _mm256_broadcastsi128_si256(eight);
    let mask = _mm256_set1_epi8(0x0f);
    // Two sums, the low and the high nibbles, so no step waits on the
    // other; integer sums, so their order changes no bit.
    let mut acc = [_mm256_setzero_si256(); 2];
    for c in 0..4 {
        let bytes = load256(&w[16 + 32 * c..]);
        let halves =
            [_mm256_and_si256(bytes, mask), _mm256_and_si256(_mm256_srli_epi16::<4>(bytes), mask)];
        for (h, q) in halves.into_iter().enumerate() {
            let s = (2 * c + h) as i16;
            let ctl = _mm256_set1_epi16(((2 * s + 1) << 8) | (2 * s));
            let spread = super::x86::shuffle::shuffle_bytes(scales, ctl);
            let pairs = _mm256_maddubs_epi16(q, load256_i8(&a[32 * s as usize..]));
            acc[h] = _mm256_add_epi32(acc[h], _mm256_madd_epi16(pairs, spread));
        }
    }
    // The minimums in one multiply: each widened twice over, the one of
    // group g beside its activation sum, the pairs summed in i32 lanes.
    let mins = _mm_cvtsi64_si128(i64::from_le_bytes(mn));
    // SAFETY: `bsums[..16]` is sixteen readable i16, as the 256-bit load
    // reads, and the load has no alignment rule.
    let sums = unsafe { _mm256_loadu_si256(bsums[..16].as_ptr().cast()) };
    let mins = _mm256_cvtepu8_epi16(_mm_unpacklo_epi8(mins, mins));
    let imin = hsum256(_mm256_madd_epi16(sums, mins));
    (hsum256(_mm256_add_epi32(acc[0], acc[1])), imin)
}

/// One half of the values of a Q6_K block, as 0..63, in four registers of 32:
/// the low nibbles of the first and second 32 bytes, then the high ones,
/// each with its two high bits from the matching bit pair of `qh`.
#[target_feature(enable = "avx2")]
pub(super) fn q6_k_values(w: &[u8], h: usize) -> [__m256i; 4] {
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

/// The values as 0..63, the -32 taken out afterwards through the
/// the group sums of activation: sum((q - 32) a) = sum(q a) - 32 sum(a).
#[target_feature(enable = "avx2")]
pub(super) fn q6_k_isum(w: &[u8], a: &[i8], bsums: &[i16]) -> i32 {
    let sc: [i16; 16] = core::array::from_fn(|g| w[192 + g] as i8 as i16);
    let mut acc = _mm256_setzero_si256();
    for h in 0..2 {
        for (k, q) in q6_k_values(w, h).into_iter().enumerate() {
            let g = 8 * h + 2 * k;
            let scale = _mm256_set_m128i(_mm_set1_epi16(sc[g + 1]), _mm_set1_epi16(sc[g]));
            let pairs = _mm256_maddubs_epi16(q, load256_i8(&a[128 * h + 32 * k..]));
            acc = _mm256_add_epi32(acc, _mm256_madd_epi16(pairs, scale));
        }
    }
    let offset: i32 = (0..16).map(|g| sc[g] as i32 * bsums[g] as i32).sum();
    hsum256(acc) - 32 * offset
}
