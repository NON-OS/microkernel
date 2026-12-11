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
//! The 512-bit kernels, written once for every class that runs them. A
//! class names its target features and how it multiplies unsigned bytes by
//! signed ones into i32 lanes: `plain` sums the products of each lane, `scaled`
//! also multiplies each 128-bit quarter by its own small scale. Both are
//! exact, so the classes differ in speed and never in bits.

macro_rules! wide_class {
    ($features:literal, $class:expr, $name:ident) => {
        use super::fold::q8_0_term;
        use super::x86::{lanes, load256, load256_i8, load_ps};
        use super::Kernels;
        use crate::quant::q8_0;
        use core::arch::x86_64::*;

        /// Two 256-bit halves as one register, `lo` in the low half.
        #[target_feature(enable = $features)]
        fn join(lo: __m256i, hi: __m256i) -> __m512i {
            _mm512_inserti64x4::<1>(_mm512_castsi256_si512(lo), hi)
        }

        /// Signed weights times signed activations: the sign of the weight moved
        /// onto the activation, so the unsigned operand is its magnitude.
        #[target_feature(enable = $features)]
        fn signed(w: __m512i, a: __m512i) -> __m512i {
            let neg = _mm512_movepi8_mask(w);
            plain(_mm512_abs_epi8(w), _mm512_mask_sub_epi8(a, neg, _mm512_setzero_si512(), a))
        }

        /// Eight Q8_0 blocks' sums, those of lane j holding block j.
        #[target_feature(enable = $features)]
        fn q8_0_sums(row: &[u8], qs: &[i8], first: usize) -> __m256i {
            let pairs: [__m512i; 4] = core::array::from_fn(|p| {
                let (b0, b1) = (first + 2 * p, first + 2 * p + 1);
                let w = join(load256(&row[34 * b0 + 2..]), load256(&row[34 * b1 + 2..]));
                signed(w, join(load256_i8(&qs[32 * b0..]), load256_i8(&qs[32 * b1..])))
            });
            super::x86_avx2_blocks::sum8(core::array::from_fn(|j| match j % 2 {
                0 => _mm512_castsi512_si256(pairs[j / 2]),
                _ => _mm512_extracti64x4_epi64::<1>(pairs[j / 2]),
            }))
        }

        #[target_feature(enable = $features)]
        fn q8_0_simd(row: &[u8], d: &[f32], qs: &[i8]) -> f32 {
            let blocks = d.len().min(row.len() / 34).min(qs.len() / 32);
            let mut acc = 0f32;
            for g in 0..blocks / 8 {
                let halves: [u16; 8] = core::array::from_fn(|j| {
                    let at = 34 * (8 * g + j);
                    u16::from_le_bytes([row[at], row[at + 1]])
                });
                // SAFETY: `halves` is eight readable u16; the load has no alignment rule.
                let dw = _mm256_cvtph_ps(unsafe { _mm_loadu_si128(halves.as_ptr().cast()) });
                let scales = _mm256_mul_ps(dw, load_ps(&d[8 * g..]));
                let terms = _mm256_mul_ps(_mm256_cvtepi32_ps(q8_0_sums(row, qs, 8 * g)), scales);
                for t in lanes(terms) {
                    acc += t;
                }
            }
            for b in blocks / 8 * 8..blocks {
                let w = &row[34 * b..34 * b + 34];
                let s = signed(
                    join(load256(&w[2..]), _mm256_setzero_si256()),
                    join(load256_i8(&qs[32 * b..]), _mm256_setzero_si256()),
                );
                acc += q8_0_term(_mm512_reduce_add_epi32(s), q8_0::scale(w), d[b]);
            }
            acc
        }

        super::x86_wide_k::wide_k!($features);

        // The table is handed out only by `kernels`, after CPUID says these
        // features are present and the OS saves their registers.
        fn q8_0_row(row: &[u8], d: &[f32], qs: &[i8]) -> f32 {
            // SAFETY: reached only through a class `kernels` checked this CPU runs.
            unsafe { q8_0_simd(row, d, qs) }
        }

        fn q4_k_row(row: &[u8], d: &[f32], qs: &[i8], bsums: &[i16]) -> f32 {
            // SAFETY: as q8_0_row.
            unsafe { q4_k_simd(row, d, qs, bsums) }
        }

        fn q6_k_row(row: &[u8], d: &[f32], qs: &[i8], bsums: &[i16]) -> f32 {
            // SAFETY: as q8_0_row.
            unsafe { q6_k_simd(row, d, qs, bsums) }
        }

        pub static $name: Kernels = Kernels {
            class: $class,
            q8_0: q8_0_row,
            q5_0: super::x86_q5::q5_0_row,
            q4_k: q4_k_row,
            q6_k: q6_k_row,
            dot8: super::x86_avx2::dot8,
            widen: super::x86_avx2::widen,
            batch: super::x86_avx2_batch::batch,
            tiles: None,
        };
    };
}

pub(crate) use wide_class;
