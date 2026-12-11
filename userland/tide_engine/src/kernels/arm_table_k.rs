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
//! The K-quants' batched kernels of each NEON table: a block values
//! unpacked once and met by every activation, each activation sums
//! folded by the shared steps. A single row is a batch of one. Expanded
//! inside `arm_table!`, whose imports they use.

macro_rules! arm_k_batches {
    ($feat:literal, $dot:ident) => {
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
    };
}

pub(super) use arm_k_batches;
