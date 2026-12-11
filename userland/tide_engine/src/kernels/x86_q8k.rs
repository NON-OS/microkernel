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
//! `q8_k::quantize` on AVX2, eight values a register. The largest
//! magnitude is a lane-wise max then a max across lanes, exact in any
//! order; the first value that has it and the scale are found as the
//! scalar code finds them; each value is scaled, rounded by adding and
//! taking away 1.5 2^23 and capped at 127 by the same operations, and
//! each sixteen summed exactly. A block holding a NaN or an infinity, or
//! whose scale overflows, goes to the scalar code, whose conversions of
//! those this does not mirror.

use crate::quant::q8_k::{self, QK};
use core::arch::x86_64::*;

/// 1.5 2^23, as `q8_k` rounding adds it.
const SHIFT: f32 = 12_582_912.0;

#[target_feature(enable = "avx2")]
pub(super) fn quantize(x: &[f32], d: &mut [f32], qs: &mut [i8], bsums: &mut [i16]) {
    let blocks = x.chunks_exact(QK).zip(qs.chunks_exact_mut(QK)).zip(bsums.chunks_exact_mut(16));
    for (((xb, qb), sb), db) in blocks.zip(d.iter_mut()) {
        let (abs, inf) =
            (_mm256_castsi256_ps(_mm256_set1_epi32(0x7fff_ffff)), _mm256_set1_ps(f32::INFINITY));
        let (mut m, mut odd) = (_mm256_setzero_ps(), _mm256_setzero_ps());
        for c in xb.chunks_exact(8) {
            // SAFETY: `c` is eight readable f32; no alignment rule.
            let a = _mm256_and_ps(unsafe { _mm256_loadu_ps(c.as_ptr()) }, abs);
            // A NaN or an infinity: not below infinity.
            odd = _mm256_or_ps(odd, _mm256_cmp_ps::<_CMP_NLT_UQ>(a, inf));
            m = _mm256_max_ps(m, a);
        }
        if _mm256_movemask_ps(odd) != 0 {
            q8_k::quantize(xb, core::slice::from_mut(db), qb, sb);
            continue;
        }
        let mut lanes = [0f32; 8];
        // SAFETY: eight writable f32; no alignment rule.
        unsafe { _mm256_storeu_ps(lanes.as_mut_ptr(), m) };
        let amax = lanes.iter().fold(0f32, |a, v| a.max(*v));
        if amax == 0.0 {
            *db = 0.0;
            qb.fill(0);
            sb.fill(0);
            continue;
        }
        let max = *xb.iter().find(|v| libm::fabsf(**v) == amax).unwrap_or(&amax);
        let iscale = -127.0 / max;
        if !iscale.is_finite() {
            // Subnormal values all: the scale overflows, and the products
            // are infinities or NaNs, which the scalar code converts.
            q8_k::quantize(xb, core::slice::from_mut(db), qb, sb);
            continue;
        }
        let (s, shift, cap) =
            (_mm256_set1_ps(iscale), _mm256_set1_ps(SHIFT), _mm256_set1_epi32(127));
        let mut q = [0i32; QK];
        for (c, o) in xb.chunks_exact(8).zip(q.chunks_exact_mut(8)) {
            // SAFETY: `c` is eight readable f32; no alignment rule.
            let v = _mm256_mul_ps(s, unsafe { _mm256_loadu_ps(c.as_ptr()) });
            let r = _mm256_sub_ps(_mm256_add_ps(v, shift), shift);
            let n = _mm256_min_epi32(_mm256_cvttps_epi32(r), cap);
            // SAFETY: `o` is eight writable i32; no alignment rule.
            unsafe { _mm256_storeu_si256(o.as_mut_ptr().cast(), n) };
        }
        for (b, v) in qb.iter_mut().zip(q) {
            *b = v as i8;
        }
        for (s, g) in sb.iter_mut().zip(q.chunks_exact(16)) {
            *s = g.iter().sum::<i32>() as i16;
        }
        *db = 1.0 / iscale;
    }
}
