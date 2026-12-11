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
//! The NEON tables' float kernels: the attention dot product and f16
//! widening.

use core::arch::aarch64::*;

#[target_feature(enable = "neon")]
fn load4(x: &[f32]) -> float32x4_t {
    let x = &x[..4];
    // SAFETY: `x` is four readable f32, and the load has no alignment rule.
    unsafe { vld1q_f32(x.as_ptr()) }
}

/// Eight running sums held as two vectors, element i into sum i mod 8,
/// each step one fused multiply-add (FMLA) as the scalar loop
/// `fused::fma`, then the sums added pairwise.
#[target_feature(enable = "neon")]
fn dot8_simd(a: &[f32], b: &[f32]) -> f32 {
    let (mut lo, mut hi) = (vdupq_n_f32(0.0), vdupq_n_f32(0.0));
    let (ca, cb) = (a.chunks_exact(8), b.chunks_exact(8));
    let (ra, rb) = (ca.remainder(), cb.remainder());
    for (x, y) in ca.zip(cb) {
        lo = vfmaq_f32(lo, load4(x), load4(y));
        hi = vfmaq_f32(hi, load4(&x[4..]), load4(&y[4..]));
    }
    let mut l = [0f32; 8];
    // SAFETY: `l` is eight writable f32, and the stores have no alignment rule.
    unsafe {
        vst1q_f32(l.as_mut_ptr(), lo);
        vst1q_f32(l.as_mut_ptr().add(4), hi);
    }
    for (i, (x, y)) in ra.iter().zip(rb).enumerate() {
        l[i] = super::fused::fma(*x, *y, l[i]);
    }
    super::fold::pairwise(l)
}

/// FCVTL widens every f16, subnormals included, to the f32 of equal value.
#[target_feature(enable = "neon")]
fn widen_simd(h: &[u16], out: &mut [f32]) {
    let n = out.len().min(h.len());
    let (mut hs, mut os) = (h[..n].chunks_exact(4), out[..n].chunks_exact_mut(4));
    for (h, o) in (&mut hs).zip(&mut os) {
        let wide: float32x4_t;
        // SAFETY: `h` is four readable u16 and `o` four writable f32, and
        // neither access has an alignment rule; FCVTL is base AArch64.
        unsafe {
            let half = vld1_u16(h.as_ptr());
            core::arch::asm!("fcvtl {0:v}.4s, {1:v}.4h", out(vreg) wide, in(vreg) half,
                options(pure, nomem, nostack));
            vst1q_f32(o.as_mut_ptr(), wide);
        }
    }
    for (o, h) in os.into_remainder().iter_mut().zip(hs.remainder()) {
        *o = crate::quant::f16_to_f32(*h);
    }
}

pub fn dot8(a: &[f32], b: &[f32]) -> f32 {
    // SAFETY: reached only through the NEON tables, which `kernels` hands
    // out on builds whose target has NEON.
    unsafe { dot8_simd(a, b) }
}

pub fn widen(h: &[u16], out: &mut [f32]) {
    // SAFETY: widen_simd needs NEON; reached only through the NEON
    // tables, which `kernels` hands out on builds whose target has NEON.
    unsafe { widen_simd(h, out) }
}
