// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The complex multiply and divide clang calls for `float _Complex`,
//! `double _Complex` and the 128-bit `long double _Complex` of aarch64
//! (`__mulsc3`, `__muldc3`, `__multc3`, `__divsc3`, `__divdc3`, `__divtc3`), which
//! `compiler_builtins` leaves to compiler-rt. Each gives the plain product or
//! quotient, and where both parts come out NaN it recovers the infinity
//! Annex G of C asks for, as compiler-rt does.

use crate::complex_parts::Complex;
use core::num::FpCategory;

macro_rules! complex_ops {
    ($float:ty, $mul:ident, $div:ident) => {
        /// (a + bi)(c + di).
        #[unsafe(no_mangle)]
        pub extern "C" fn $mul(a: $float, b: $float, c: $float, d: $float) -> Complex<$float> {
            type C = Complex<$float>;
            let z = C::product(a, b, c, d);
            if !(z.re.is_nan() && z.im.is_nan()) {
                return z;
            }
            let (mut a, mut b, mut c, mut d) = (a, b, c, d);
            let mut again = false;
            if a.is_infinite() || b.is_infinite() {
                (a, b, c, d) = (C::box_inf(a), C::box_inf(b), C::nan_to_zero(c), C::nan_to_zero(d));
                again = true;
            }
            if c.is_infinite() || d.is_infinite() {
                (a, b, c, d) = (C::nan_to_zero(a), C::nan_to_zero(b), C::box_inf(c), C::box_inf(d));
                again = true;
            }
            let partial_inf = [a * c, b * d, a * d, b * c].iter().any(|p| p.is_infinite());
            if !again && partial_inf {
                (a, b, c, d) =
                    (C::nan_to_zero(a), C::nan_to_zero(b), C::nan_to_zero(c), C::nan_to_zero(d));
                again = true;
            }
            if !again {
                return z;
            }
            let p = C::product(a, b, c, d);
            C { re: <$float>::INFINITY * p.re, im: <$float>::INFINITY * p.im }
        }

        /// (a + bi) / (c + di), the divisor scaled near 1 first so its
        /// square neither overflows nor underflows.
        #[unsafe(no_mangle)]
        pub extern "C" fn $div(a: $float, b: $float, c: $float, d: $float) -> Complex<$float> {
            type C = Complex<$float>;
            let largest = C::larger(c.abs(), d.abs());
            let shift = C::exponent(largest).unwrap_or(0);
            let (sc, sd) = (C::scale(c, -shift), C::scale(d, -shift));
            let denom = sc * sc + sd * sd;
            let z = C {
                re: C::scale((a * sc + b * sd) / denom, -shift),
                im: C::scale((b * sc - a * sd) / denom, -shift),
            };
            if !(z.re.is_nan() && z.im.is_nan()) {
                return z;
            }
            if denom.classify() == FpCategory::Zero && !(a.is_nan() && b.is_nan()) {
                let inf = <$float>::INFINITY.copysign(sc);
                return C { re: inf * a, im: inf * b };
            }
            if (a.is_infinite() || b.is_infinite()) && sc.is_finite() && sd.is_finite() {
                let (a, b) = (C::box_inf(a), C::box_inf(b));
                return C {
                    re: <$float>::INFINITY * (a * sc + b * sd),
                    im: <$float>::INFINITY * (b * sc - a * sd),
                };
            }
            if largest.is_infinite() && a.is_finite() && b.is_finite() {
                let (sc, sd) = (C::box_inf(sc), C::box_inf(sd));
                return C { re: 0.0 * (a * sc + b * sd), im: 0.0 * (b * sc - a * sd) };
            }
            z
        }
    };
}

complex_ops!(f32, __mulsc3, __divsc3);
complex_ops!(f64, __muldc3, __divdc3);
complex_ops!(f128, __multc3, __divtc3);
