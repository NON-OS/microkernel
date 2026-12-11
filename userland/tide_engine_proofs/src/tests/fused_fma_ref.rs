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
//! The exact reference `fused_fma` holds `kernels::fused::fma` to: a * b
//! is exact in f64 (two 24-bit significands); the rounding error of the sum in
//! f64 is exact by TwoSum; the sum rounds to f32 as the exact value does
//! except on the midpoint of two f32 values, where the error sign
//! decides. NaN in, NaN out; overflow rounds as IEEE rounds it to f32.

use tide_engine::kernels::fused::fma;

/// The f32 one step from `x` toward `up` direction, its value in f64:
/// past the largest finite value, 2^128 (where rounding meets infinity).
fn step(x: f32, up: bool) -> f64 {
    if x.is_infinite() {
        return x as f64;
    }
    let b = x.to_bits();
    let next = match (x == 0.0, x > 0.0 || (x == 0.0 && up), up) {
        (true, _, true) => 1,
        (true, _, false) => 0x8000_0001,
        (false, true, true) | (false, false, false) => b + 1,
        (false, _, _) => b - 1,
    };
    let n = f32::from_bits(next);
    if n.is_infinite() {
        2f64.powi(128).copysign(n as f64)
    } else {
        n as f64
    }
}

pub(super) fn reference(a: f32, b: f32, c: f32) -> f32 {
    let (p, cd) = (a as f64 * b as f64, c as f64);
    let s = p + cd;
    if !s.is_finite() || !p.is_finite() {
        return s as f32;
    }
    if s == 0.0 {
        // An exact zero sum: f64 gave it the sign IEEE gives the f32 one.
        return s as f32;
    }
    let bb = s - p;
    let err = (p - (s - bb)) + (cd - bb);
    let r = s as f32;
    let rd = if r.is_infinite() { 2f64.powi(128).copysign(s) } else { r as f64 };
    if err == 0.0 || rd == s {
        return r;
    }
    // The other candidate: one step from r toward s.
    let other = step(if r.is_infinite() { f32::MAX.copysign(s as f32) } else { r }, s > rd);
    let mid = (rd + other) / 2.0;
    if s != mid {
        return r;
    }
    // On the midpoint: the exact value lies on the error side of it.
    let toward = if err > 0.0 { rd.max(other) } else { rd.min(other) };
    if toward.abs() >= 2f64.powi(128) {
        f32::INFINITY.copysign(s as f32)
    } else {
        toward as f32
    }
}

/// `fma(a, b, c)` against the reference, and on x86 with FMA against the
/// instruction too.
pub(super) fn check(a: f32, b: f32, c: f32) {
    let (got, want) = (fma(a, b, c), reference(a, b, c));
    if want.is_nan() {
        assert!(got.is_nan(), "fma({a:e}, {b:e}, {c:e}) = {got:e}, want NaN");
    } else {
        assert_eq!(
            got.to_bits(),
            want.to_bits(),
            "fma({a:e}, {b:e}, {c:e}) = {got:e}, want {want:e}"
        );
    }
    #[cfg(target_arch = "x86_64")]
    if std::is_x86_feature_detected!("fma") && !want.is_nan() {
        use std::arch::x86_64::*;
        // SAFETY: FMA is present (checked); the operations touch no memory.
        let hw =
            unsafe { _mm_cvtss_f32(_mm_fmadd_ss(_mm_set_ss(a), _mm_set_ss(b), _mm_set_ss(c))) };
        assert_eq!(got.to_bits(), hw.to_bits(), "fma({a:e}, {b:e}, {c:e}) against the instruction");
    }
}
