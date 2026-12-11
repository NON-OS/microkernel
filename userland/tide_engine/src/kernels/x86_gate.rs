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
//! SwiGLU gate eight lanes at a time. the expf of libm takes one path for
//! every |x| strictly between 2^-14 and 87.3365 (0x39000000 < |x| bits <
//! 0x42aeac50): an argument reduction by k ln2 with k in -126..=126, a
//! rational approximation, and a scale by 2^k that is one multiply. Each
//! step is an f32 operation, never fused, so the lanes give the bits of the libm; a
//! run of eight with any value off that path is computed by `gate::gate`.

use core::arch::x86_64::*;

const LN2_HI: f32 = 6.931_457_5e-1;
const LN2_LO: f32 = 1.428_606_8e-6;
const INV_LN2: f32 = 1.442_695_1;
const P1: f32 = 1.666_662_5e-1;
const P2: f32 = -2.766_733_3e-3;

/// libm expf in each lane whose |x| is on the path above.
#[target_feature(enable = "avx2")]
fn exp8(x: __m256) -> __m256 {
    let bits = _mm256_castps_si256(x);
    let hx = _mm256_and_si256(bits, _mm256_set1_epi32(0x7fff_ffff));
    let neg = _mm256_srli_epi32::<31>(bits);
    let negative = _mm256_castsi256_ps(_mm256_srai_epi32::<31>(bits));
    // |x| > 1.5 ln2: k = (x / ln2 + 1/2 with x sign), truncated.
    let half = _mm256_blendv_ps(_mm256_set1_ps(0.5), _mm256_set1_ps(-0.5), negative);
    let k_far = _mm256_cvttps_epi32(_mm256_add_ps(_mm256_mul_ps(_mm256_set1_ps(INV_LN2), x), half));
    // 0.5 ln2 < |x| <= 1.5 ln2: k = 1 - 2 sign. Nearer: k = 0.
    let k_near = _mm256_sub_epi32(_mm256_set1_epi32(1), _mm256_slli_epi32::<1>(neg));
    let far = _mm256_cmpgt_epi32(hx, _mm256_set1_epi32(0x3f85_1592));
    let mid = _mm256_cmpgt_epi32(hx, _mm256_set1_epi32(0x3eb1_7218));
    let k = _mm256_and_si256(mid, _mm256_blendv_epi8(k_near, k_far, far));
    // With k = 0 these give hi = x, lo = 0 and r = x, as libm k = 0 path.
    let kf = _mm256_cvtepi32_ps(k);
    let hi = _mm256_sub_ps(x, _mm256_mul_ps(kf, _mm256_set1_ps(LN2_HI)));
    let lo = _mm256_mul_ps(kf, _mm256_set1_ps(LN2_LO));
    let r = _mm256_sub_ps(hi, lo);
    let rr = _mm256_mul_ps(r, r);
    let poly = _mm256_add_ps(_mm256_set1_ps(P1), _mm256_mul_ps(rr, _mm256_set1_ps(P2)));
    let c = _mm256_sub_ps(r, _mm256_mul_ps(rr, poly));
    let q = _mm256_div_ps(_mm256_mul_ps(r, c), _mm256_sub_ps(_mm256_set1_ps(2.0), c));
    let y = _mm256_add_ps(_mm256_set1_ps(1.0), _mm256_add_ps(_mm256_sub_ps(q, lo), hi));
    // 2^k is normal for every k on the path, so the scale is one multiply.
    let scale = _mm256_slli_epi32::<23>(_mm256_add_epi32(k, _mm256_set1_epi32(127)));
    _mm256_mul_ps(y, _mm256_castsi256_ps(scale))
}

/// Whether every lane |x| is on the path of the exp8.
#[target_feature(enable = "avx2")]
fn on_path(x: __m256) -> bool {
    let hx = _mm256_and_si256(_mm256_castps_si256(x), _mm256_set1_epi32(0x7fff_ffff));
    let above = _mm256_cmpgt_epi32(hx, _mm256_set1_epi32(0x3900_0000));
    let below = _mm256_cmpgt_epi32(_mm256_set1_epi32(0x42ae_ac50), hx);
    _mm256_movemask_epi8(_mm256_and_si256(above, below)) == -1
}

#[target_feature(enable = "avx2")]
fn gate_simd(g: &[f32], u: &[f32], out: &mut [f32]) {
    let n = out.len().min(g.len()).min(u.len());
    let whole = n - n % 8;
    for i in (0..whole).step_by(8) {
        // SAFETY: i + 8 <= n, within g, u and out; the loads and the store
        // have no alignment rule.
        unsafe {
            let gv = _mm256_loadu_ps(g.as_ptr().add(i));
            let minus = _mm256_xor_ps(gv, _mm256_set1_ps(-0.0));
            if !on_path(minus) {
                super::gate::gate(&g[i..i + 8], &u[i..i + 8], &mut out[i..i + 8]);
                continue;
            }
            let e = exp8(minus);
            let s = _mm256_div_ps(gv, _mm256_add_ps(_mm256_set1_ps(1.0), e));
            let r = _mm256_mul_ps(s, _mm256_loadu_ps(u.as_ptr().add(i)));
            _mm256_storeu_ps(out.as_mut_ptr().add(i), r);
        }
    }
    super::gate::gate(&g[whole..n], &u[whole..n], &mut out[whole..n]);
}

// Handed out only in the tables of x86 classes `kernels` hands out after
// CPUID says AVX2 is present and the OS saves its registers.
pub(super) fn gate(g: &[f32], u: &[f32], out: &mut [f32]) {
    // SAFETY: reached only through a class `kernels` checked this CPU runs.
    unsafe { gate_simd(g, u, out) }
}
