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
//! Q6_K on 512-bit registers, with the steps of `x86_wide_k`: for every
//! class with AVX-512BW, one row at a time.

use super::fold::fold_q6_k;
use super::x86::load256;
use super::x86_wide_k::{join, load512, load512_i8, scaled, tree};
use super::x86_wide_spread as spread;
use core::arch::x86_64::*;

mod rows4;

/// The values as 0..63, the -32 taken out afterwards through the
/// the group sums of activation: sum((q - 32) a) = sum(q a) - 32 sum(a).
/// Half the 64 low-nibble bytes of h and 32 high-bit bytes give two
/// 64-value steps: the low nibbles with bit pairs 0 and 1 of the
/// high bytes, then the high nibbles with pairs 2 and 3.
#[target_feature(enable = "avx512f,avx512bw,avx2,f16c")]
fn q6_k_isum(w: &[u8], a: &[i8], bsums: &[i16]) -> i32 {
    super::x86::ahead(w);
    // SAFETY: `w[192..208]` is sixteen readable bytes; no alignment rule.
    let sixteen = unsafe { _mm_loadu_si128(w[192..208].as_ptr().cast()) };
    let scales = _mm512_castsi256_si512(_mm256_cvtepi8_epi16(sixteen));
    let (lo4, two) = (_mm512_set1_epi8(0x0f), _mm512_set1_epi8(0x03));
    let mut out = [_mm512_setzero_si512(); 4];
    for h in 0..2 {
        let ql = load512(&w[64 * h..]);
        let qh = load256(&w[128 + 32 * h..]);
        let qh = join(qh, _mm256_srli_epi16::<2>(qh));
        let steps = [(ql, qh), (_mm512_srli_epi16::<4>(ql), _mm512_srli_epi16::<4>(qh))];
        for (p, (low, high)) in steps.into_iter().enumerate() {
            let high = _mm512_slli_epi16::<4>(_mm512_and_si512(high, two));
            let q = _mm512_or_si512(_mm512_and_si512(low, lo4), high);
            let c = 2 * h + p;
            out[c] = scaled(q, load512_i8(&a[64 * c..]), spread::q6_k(scales, c));
        }
    }
    let sc: [i16; 16] = core::array::from_fn(|g| w[192 + g] as i8 as i16);
    let offset: i32 = (0..16).map(|g| sc[g] as i32 * bsums[g] as i32).sum();
    _mm512_reduce_add_epi32(tree(out)) - 32 * offset
}

#[target_feature(enable = "avx512f,avx512bw,avx2,f16c")]
fn q6_k_simd(row: &[u8], d: &[f32], qs: &[i8], bsums: &[i16]) -> f32 {
    fold_q6_k!(row, d, qs, bsums, super::x86_f16::q6_k_multiplier, |w, a, s| q6_k_isum(w, a, s))
}

// Handed out only in the tables of classes `kernels` hands out after CPUID
// says AVX-512BW is present and the OS saves its registers.
pub(super) fn q6_k_row(row: &[u8], d: &[f32], qs: &[i8], bsums: &[i16]) -> f32 {
    // SAFETY: reached only through a class `kernels` checked this CPU runs.
    unsafe { q6_k_simd(row, d, qs, bsums) }
}

// Handed out only in the tables of classes `kernels` hands out after CPUID
// says AVX-512BW is present and the OS saves its registers.
pub(super) fn q6_k_four(
    w: &[u8],
    row_bytes: usize,
    d: &[f32],
    qs: &[i8],
    bsums: &[i16],
    out: &mut [f32],
) {
    // SAFETY: reached only through a class `kernels` checked this CPU runs.
    unsafe { rows4::q6_k_rows4(w, row_bytes, d, qs, bsums, out) }
}
