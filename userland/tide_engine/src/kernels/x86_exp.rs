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
//! `exp::exp` eight lanes at a time on AVX2: the same operations in the
//! same order, each lane rounding as the scalar code rounds, so each lane
//! has the bits of the scalar result.

use super::exp::{C, FLOOR, LN2_HI, LN2_LO, LOG2E, ROUND};
use super::x86::{lanes, load_ps};
use core::arch::x86_64::*;

#[target_feature(enable = "avx2")]
fn exp8(x: __m256) -> __m256 {
    let keep = _mm256_cmp_ps::<_CMP_GE_OQ>(x, _mm256_set1_ps(FLOOR));
    let round = _mm256_set1_ps(ROUND);
    let n = _mm256_sub_ps(_mm256_add_ps(_mm256_mul_ps(x, _mm256_set1_ps(LOG2E)), round), round);
    let r = _mm256_sub_ps(
        _mm256_sub_ps(x, _mm256_mul_ps(n, _mm256_set1_ps(LN2_HI))),
        _mm256_mul_ps(n, _mm256_set1_ps(LN2_LO)),
    );
    let mut p = _mm256_set1_ps(C[0]);
    for c in &C[1..] {
        p = _mm256_add_ps(_mm256_mul_ps(p, r), _mm256_set1_ps(*c));
    }
    let bits =
        _mm256_slli_epi32::<23>(_mm256_add_epi32(_mm256_cvtps_epi32(n), _mm256_set1_epi32(127)));
    let e = _mm256_mul_ps(p, _mm256_castsi256_ps(bits));
    _mm256_and_ps(e, keep)
}

/// Each value of `s` replaced by its `exp::exp`.
#[target_feature(enable = "avx2")]
pub(super) fn exp_all(s: &mut [f32]) {
    let mut chunks = s.chunks_exact_mut(8);
    for c in &mut chunks {
        c.copy_from_slice(&lanes(exp8(load_ps(c))));
    }
    for v in chunks.into_remainder() {
        *v = super::exp::exp(*v);
    }
}
