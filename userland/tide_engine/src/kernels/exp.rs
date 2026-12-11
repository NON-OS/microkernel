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
//! The exponential of Tide for the softmax of the attention, one algorithm every
//! class computes with the same operations in the same order (multiply
//! then add, never fused), so every class gives the same bits:
//! - x below -87 gives 0 (e^-87, about 1.6e-38, is near f32 least
//!   normal, 2^-126; a softmax weight that small changes nothing), and so
//!   does NaN;
//! - n = x log2(e) rounded half to even (by adding and taking away
//!   1.5 2^23), r = x - n ln2_hi - n ln2_lo, with
//!   ln2_hi short enough that n ln2_hi is exact;
//! - e^r by the Taylor polynomial to r^7, by the rule of Horner;
//! - times 2^n, made from its bits.
//!
//! It is for x <= 0, as the scores of a softmax less their maximum are. Its
//! error against the expf of libm is bounded in tide_engine_proofs (exp_bound).

/// Below this, the result is 0.
pub const FLOOR: f32 = -87.0;
pub const LOG2E: f32 = core::f32::consts::LOG2_E;
/// ln 2 split: the high part has 9 significant bits, so n times it is
/// exact for every n the domain gives.
pub const LN2_HI: f32 = 355.0 / 512.0;
pub const LN2_LO: f32 = -2.121_944_4e-4;
/// 1.5 2^23: adding then taking it away rounds a float below 2^22 in
/// magnitude to an integer, half to even, in the default rounding mode.
pub const ROUND: f32 = 12_582_912.0;
/// 1/k! for k = 7 down to 1, then 1.
pub const C: [f32; 8] =
    [1.0 / 5040.0, 1.0 / 720.0, 1.0 / 120.0, 1.0 / 24.0, 1.0 / 6.0, 0.5, 1.0, 1.0];

/// e^x for x <= 0 (x above 0 is outside the domain; it is computed the
/// same way, and is not used).
pub fn exp(x: f32) -> f32 {
    if x.is_nan() || x < FLOOR {
        return 0.0;
    }
    let n = (x * LOG2E + ROUND) - ROUND;
    let r = (x - n * LN2_HI) - n * LN2_LO;
    let mut p = C[0];
    for c in &C[1..] {
        p = p * r + c;
    }
    p * f32::from_bits(((n as i32 + 127) as u32) << 23)
}

/// Each value of `s` replaced by its `exp`, eight at a time on the classes
/// with AVX2 (`x86_exp`), with the same bits on every class.
pub fn exp_slice(k: &super::Kernels, s: &mut [f32]) {
    #[cfg(target_arch = "x86_64")]
    if matches!(
        k.class,
        tide_abi::CpuClass::X86V3
            | tide_abi::CpuClass::X86Avx512
            | tide_abi::CpuClass::X86Vnni
            | tide_abi::CpuClass::X86Amx
    ) {
        // SAFETY: the table of an AVX2 class is handed out only once CPUID shows
        // AVX2, which exp_all needs.
        unsafe { super::x86_exp::exp_all(s) };
        return;
    }
    let _ = k;
    s.iter_mut().for_each(|v| *v = exp(*v));
}
