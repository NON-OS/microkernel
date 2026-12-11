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
//! The batched Q4_K of AVX2: the weights of each block unpacked into registers once,
//! then met by the activations eight at a time. The eight activations'
//! integer sums are reduced into one register (exact, so in any order),
//! and their block terms folded side by side, lane i doing activation i
//! `fold::q4_k_step` in its order; a last few activations go one at a time.

use super::batch::ActRow;
use super::fold::q4_k_step;
use super::x86::{hsum256, load256, load256_i8};
use crate::quant::q4_k;
use core::arch::x86_64::*;

/// Lane i: the sum of `v[i]` eight lanes.
#[target_feature(enable = "avx2")]
fn reduce8(v: [__m256i; 8]) -> __m256i {
    let (a, b) = (_mm256_hadd_epi32(v[0], v[1]), _mm256_hadd_epi32(v[2], v[3]));
    let (c, d) = (_mm256_hadd_epi32(v[4], v[5]), _mm256_hadd_epi32(v[6], v[7]));
    let (e, f) = (_mm256_hadd_epi32(a, b), _mm256_hadd_epi32(c, d));
    _mm256_add_epi32(
        _mm256_permute2x128_si256::<0x20>(e, f),
        _mm256_permute2x128_si256::<0x31>(e, f),
    )
}

/// Activation `a` products with block `b` values and its minimums'
/// sum, each as eight i32 lanes to be summed.
#[target_feature(enable = "avx2")]
fn lanes(
    q: &[__m256i; 8],
    scale: &[__m256i; 8],
    mins: __m256i,
    a: &ActRow,
    b: usize,
) -> (__m256i, __m256i) {
    let x = &a.qs[256 * b..];
    let mut acc = _mm256_setzero_si256();
    for s in 0..8 {
        let pairs = _mm256_maddubs_epi16(q[s], load256_i8(&x[32 * s..]));
        acc = _mm256_add_epi32(acc, _mm256_madd_epi16(pairs, scale[s]));
    }
    // SAFETY: sixteen readable i16 from 16 b, as the 256-bit load reads,
    // and the load has no alignment rule.
    let sums = unsafe { _mm256_loadu_si256(a.bsums[16 * b..16 * b + 16].as_ptr().cast()) };
    (acc, _mm256_madd_epi16(sums, mins))
}

#[target_feature(enable = "avx2,f16c")]
pub(super) fn q4_k(row: &[u8], acts: &[ActRow], out: &mut [f32]) {
    out.fill(0.0);
    let mask = _mm256_set1_epi8(0x0f);
    let eights = acts.len() / 8 * 8;
    for (b, w) in row.chunks_exact(144).enumerate() {
        let (sc, mn) = q4_k::scales_mins(&w[4..16]);
        let (dw, mw) = super::x86_f16::q4_k_multipliers(w);
        let q: [__m256i; 8] = core::array::from_fn(|s| {
            let bytes = load256(&w[16 + 32 * (s / 2)..]);
            let v = if s % 2 == 0 { bytes } else { _mm256_srli_epi16::<4>(bytes) };
            _mm256_and_si256(v, mask)
        });
        let scale: [__m256i; 8] = core::array::from_fn(|s| _mm256_set1_epi16(sc[s] as i16));
        // Each minimum twice, beside its two groups' activation sums.
        let twice = _mm_cvtsi64_si128(i64::from_le_bytes(mn));
        let mins = _mm256_cvtepu8_epi16(_mm_unpacklo_epi8(twice, twice));
        let (dw8, mw8) = (_mm256_set1_ps(dw), _mm256_set1_ps(mw));
        for at in (0..eights).step_by(8) {
            let mut isum = [_mm256_setzero_si256(); 8];
            let mut imin = [_mm256_setzero_si256(); 8];
            for i in 0..8 {
                (isum[i], imin[i]) = lanes(&q, &scale, mins, &acts[at + i], b);
            }
            let (isum, imin) =
                (_mm256_cvtepi32_ps(reduce8(isum)), _mm256_cvtepi32_ps(reduce8(imin)));
            let mut da = [0f32; 8];
            for (d, a) in da.iter_mut().zip(&acts[at..at + 8]) {
                *d = a.d[b];
            }
            let o = &mut out[at..at + 8];
            // SAFETY: `da` and `o` are eight f32, as the loads and the store
            // use, and none has an alignment rule.
            unsafe {
                let da = _mm256_loadu_ps(da.as_ptr());
                // acc += (dw * da) * isum; acc -= (mw * da) * imin: q4_k_step.
                let mut acc = _mm256_loadu_ps(o.as_ptr());
                acc = _mm256_add_ps(acc, _mm256_mul_ps(_mm256_mul_ps(dw8, da), isum));
                acc = _mm256_sub_ps(acc, _mm256_mul_ps(_mm256_mul_ps(mw8, da), imin));
                _mm256_storeu_ps(o.as_mut_ptr(), acc);
            }
        }
        for (o, a) in out[eights..].iter_mut().zip(&acts[eights..]) {
            let (acc, min) = lanes(&q, &scale, mins, a, b);
            q4_k_step(o, hsum256(acc), hsum256(min), dw, mw, a.d[b]);
        }
    }
}
