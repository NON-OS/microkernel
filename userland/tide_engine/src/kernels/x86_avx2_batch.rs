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
//! The batched kernels of AVX2: the weights of each block unpacked into registers
//! once, then met by every activation row, the terms of each row added by the
//! fold steps in block order.

use super::batch::{one_by_one, ActRow, BatchKind};
use super::fold::q6_k_step;
use super::x86::{hsum256, load256_i8};
use super::x86_avx2_blocks::q6::q6_k_values;
use crate::quant::q6_k;
use core::arch::x86_64::*;

#[target_feature(enable = "avx2")]
fn q6_k(row: &[u8], acts: &[ActRow], out: &mut [f32]) {
    out.fill(0.0);
    for (b, w) in row.chunks_exact(210).enumerate() {
        let sc: [i16; 16] = core::array::from_fn(|g| w[192 + g] as i8 as i16);
        let (h0, h1) = (q6_k_values(w, 0), q6_k_values(w, 1));
        let q = [h0[0], h0[1], h0[2], h0[3], h1[0], h1[1], h1[2], h1[3]];
        let scale: [__m256i; 8] = core::array::from_fn(|k| {
            _mm256_set_m128i(_mm_set1_epi16(sc[2 * k + 1]), _mm_set1_epi16(sc[2 * k]))
        });
        let dw = q6_k::multiplier(w);
        for (o, a) in out.iter_mut().zip(acts) {
            let x = &a.qs[256 * b..];
            let mut acc = _mm256_setzero_si256();
            for k in 0..8 {
                let pairs = _mm256_maddubs_epi16(q[k], load256_i8(&x[32 * k..]));
                acc = _mm256_add_epi32(acc, _mm256_madd_epi16(pairs, scale[k]));
            }
            let sums = &a.bsums[16 * b..];
            let offset: i32 = (0..16).map(|g| sc[g] as i32 * sums[g] as i32).sum();
            q6_k_step(o, hsum256(acc) - 32 * offset, dw, a.d[b]);
        }
    }
}

/// The table entry: reached only through a class `kernels` checked has
/// AVX2 and F16C; the 512-bit classes share it, since the bits of a row are the
/// same whichever class forms them.
///
/// A Q8_0 row is short and its blocks need no unpacking, so it stays in L1
/// and each activation meets it through the row kernel of the class, whose
/// eight-block reduction is cheaper than reducing a block at a time.
pub fn batch(k: &super::Kernels, kind: BatchKind, row: &[u8], acts: &[ActRow], out: &mut [f32]) {
    match kind {
        BatchKind::Q8_0 | BatchKind::Q5_0 => one_by_one(k, kind, row, acts, out),
        // SAFETY: only the AVX2 and 512-bit tables name this function, and
        // `kernels` hands those out after CPUID shows AVX2 and F16C.
        BatchKind::Q4K => unsafe { super::x86_avx2_batch_k4::q4_k(row, acts, out) },
        // SAFETY: q6_k needs AVX2 and F16C, as q4_k does, and is named only
        // in the same tables.
        BatchKind::Q6K => unsafe { q6_k(row, acts, out) },
    }
}
