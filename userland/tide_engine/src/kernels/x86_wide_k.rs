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
//! The 512-bit K-quant kernels, expanded inside `wide_class!` so they use
//! that class `scaled` products and its target features.

macro_rules! wide_k {
    ($features:literal) => {
        use super::fold::{fold_q4_k, fold_q6_k};
        use crate::quant::q4_k;

        #[target_feature(enable = $features)]
        fn q4_k_isums(w: &[u8], a: &[i8], bsums: &[i16]) -> (i32, i32) {
            let (sc, mn) = q4_k::scales_mins(&w[4..16]);
            let mask = _mm512_set1_epi8(0x0f);
            let mut acc = _mm512_setzero_si512();
            for p in 0..2 {
                let bytes = join(load256(&w[16 + 64 * p..]), load256(&w[48 + 64 * p..]));
                let lo = _mm512_and_si512(bytes, mask);
                let hi = _mm512_and_si512(_mm512_srli_epi16::<4>(bytes), mask);
                for (k, q) in [(0, lo), (1, hi)] {
                    let (s0, s1) = (4 * p + k, 4 * p + k + 2);
                    let av = join(load256_i8(&a[32 * s0..]), load256_i8(&a[32 * s1..]));
                    let quarter = [sc[s0] as i16, sc[s0] as i16, sc[s1] as i16, sc[s1] as i16];
                    acc = _mm512_add_epi32(acc, scaled(q, av, quarter));
                }
            }
            let imin = (0..16).map(|g| bsums[g] as i32 * mn[g / 2] as i32).sum();
            (_mm512_reduce_add_epi32(acc), imin)
        }

        #[target_feature(enable = $features)]
        fn q6_k_isum(w: &[u8], a: &[i8], bsums: &[i16]) -> i32 {
            let sc: [i16; 16] = core::array::from_fn(|g| w[192 + g] as i8 as i16);
            let mut acc = _mm512_setzero_si512();
            for h in 0..2 {
                let q = super::x86_avx2_blocks::q6_k_values(w, h);
                for pair in 0..2 {
                    let g = 8 * h + 4 * pair;
                    let qv = join(q[2 * pair], q[2 * pair + 1]);
                    let at = 128 * h + 64 * pair;
                    let av = join(load256_i8(&a[at..]), load256_i8(&a[at + 32..]));
                    acc = _mm512_add_epi32(
                        acc,
                        scaled(qv, av, [sc[g], sc[g + 1], sc[g + 2], sc[g + 3]]),
                    );
                }
            }
            let offset: i32 = (0..16).map(|g| sc[g] as i32 * bsums[g] as i32).sum();
            _mm512_reduce_add_epi32(acc) - 32 * offset
        }

        #[target_feature(enable = $features)]
        fn q4_k_simd(row: &[u8], d: &[f32], qs: &[i8], bsums: &[i16]) -> f32 {
            fold_q4_k!(row, d, qs, bsums, |w, a, s| q4_k_isums(w, a, s))
        }

        #[target_feature(enable = $features)]
        fn q6_k_simd(row: &[u8], d: &[f32], qs: &[i8], bsums: &[i16]) -> f32 {
            fold_q6_k!(row, d, qs, bsums, |w, a, s| q6_k_isum(w, a, s))
        }
    };
}

pub(crate) use wide_k;
