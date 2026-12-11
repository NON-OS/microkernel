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
//! One NEON table per way of multiplying 16 byte pairs into four sums.
//! Integer block sums are exact whatever the order, and the scalar fold
//! turns them into the bits of the scalar table.

macro_rules! arm_table {
    ($name:ident, $class:expr, $feat:literal, $dot:ident, $tiles:expr) => {
        use super::arm::{load, load_i8, q4_k_values, q5_0_values, q6_k_values};
        use super::batch::{one_by_one, ActRow, BatchKind};
        use super::fold::{fold_q5_0, fold_q8_0, q4_k_step, q6_k_step};
        use super::Kernels;
        use crate::quant::{q4_k, q6_k};
        use core::arch::aarch64::*;

        #[target_feature(enable = $feat)]
        fn q8_0_block(w: &[u8], a: &[i8]) -> i32 {
            let acc = $dot(vdupq_n_s32(0), vreinterpretq_s8_u8(load(&w[2..])), load_i8(a));
            vaddvq_s32($dot(acc, vreinterpretq_s8_u8(load(&w[18..])), load_i8(&a[16..])))
        }

        #[target_feature(enable = $feat)]
        fn q8_0_simd(row: &[u8], d: &[f32], qs: &[i8]) -> f32 {
            fold_q8_0!(row, d, qs, |w, a| q8_0_block(w, a))
        }

        #[target_feature(enable = $feat)]
        fn q5_0_simd(row: &[u8], d: &[f32], qs: &[i8]) -> f32 {
            fold_q5_0!(row, d, qs, |w, a| {
                let [lo, hi] = q5_0_values(w);
                let acc = $dot(vdupq_n_s32(0), lo, load_i8(a));
                vaddvq_s32($dot(acc, hi, load_i8(&a[16..])))
            })
        }

        #[target_feature(enable = $feat)]
        fn q4_k_batch(row: &[u8], acts: &[ActRow], out: &mut [f32]) {
            out.fill(0.0);
            for (b, w) in row.chunks_exact(144).enumerate() {
                let (sc, mn) = q4_k::scales_mins(&w[4..16]);
                let (dw, mw) = q4_k::multipliers(w);
                let q = q4_k_values(w);
                for (o, a) in out.iter_mut().zip(acts) {
                    let x = &a.qs[256 * b..];
                    let mut total = vdupq_n_s32(0);
                    for s in 0..8 {
                        let acc = $dot(vdupq_n_s32(0), q[2 * s], load_i8(&x[32 * s..]));
                        let acc = $dot(acc, q[2 * s + 1], load_i8(&x[32 * s + 16..]));
                        total = vmlaq_n_s32(total, acc, sc[s] as i32);
                    }
                    let sums = &a.bsums[16 * b..];
                    let imin = (0..16).map(|g| sums[g] as i32 * mn[g / 2] as i32).sum();
                    q4_k_step(o, vaddvq_s32(total), imin, dw, mw, a.d[b]);
                }
            }
        }

        #[target_feature(enable = $feat)]
        fn q6_k_batch(row: &[u8], acts: &[ActRow], out: &mut [f32]) {
            out.fill(0.0);
            for (b, w) in row.chunks_exact(210).enumerate() {
                let sc: [i32; 16] = core::array::from_fn(|g| w[192 + g] as i8 as i32);
                let dw = q6_k::multiplier(w);
                let q = q6_k_values(w);
                for (o, a) in out.iter_mut().zip(acts) {
                    let x = &a.qs[256 * b..];
                    let mut total = vdupq_n_s32(0);
                    for g in 0..16 {
                        let acc = $dot(vdupq_n_s32(0), q[g], load_i8(&x[16 * g..]));
                        total = vmlaq_n_s32(total, acc, sc[g]);
                    }
                    q6_k_step(o, vaddvq_s32(total), dw, a.d[b]);
                }
            }
        }

        fn q8_0_row(row: &[u8], d: &[f32], qs: &[i8]) -> f32 {
            // SAFETY: reached only through this table, which `kernels`
            // hands out once the CPU has the instructions of the class.
            unsafe { q8_0_simd(row, d, qs) }
        }

        fn q5_0_row(row: &[u8], d: &[f32], qs: &[i8]) -> f32 {
            // SAFETY: as q8_0_row.
            unsafe { q5_0_simd(row, d, qs) }
        }

        fn q4_k_row(row: &[u8], d: &[f32], qs: &[i8], bsums: &[i16]) -> f32 {
            let mut out = [0f32];
            // SAFETY: as q8_0_row.
            unsafe { q4_k_batch(row, &[ActRow { d, qs, bsums }], &mut out) };
            out[0]
        }

        fn q6_k_row(row: &[u8], d: &[f32], qs: &[i8], bsums: &[i16]) -> f32 {
            let mut out = [0f32];
            // SAFETY: as q8_0_row.
            unsafe { q6_k_batch(row, &[ActRow { d, qs, bsums }], &mut out) };
            out[0]
        }

        fn batch(k: &Kernels, kind: BatchKind, row: &[u8], acts: &[ActRow], out: &mut [f32]) {
            match kind {
                BatchKind::Q8_0 | BatchKind::Q5_0 => one_by_one(k, kind, row, acts, out),
                // SAFETY: as q8_0_row.
                BatchKind::Q4K => unsafe { q4_k_batch(row, acts, out) },
                // SAFETY: as q8_0_row.
                BatchKind::Q6K => unsafe { q6_k_batch(row, acts, out) },
            }
        }

        pub static $name: Kernels = Kernels {
            class: $class,
            q8_0: q8_0_row,
            q5_0: q5_0_row,
            q4_k: q4_k_row,
            q6_k: q6_k_row,
            dot8: super::arm_float::dot8,
            widen: super::arm_float::widen,
            batch,
            tiles: $tiles,
        };
    };
}

pub(super) use arm_table;
