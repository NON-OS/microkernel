// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What the complex multiply and divide of `complex.rs` are made of: the
//! value as C returns it, and for each float width the exponent and the
//! scaling by a power of two read from the bits, so no libm function is
//! called, and the boxing of infinities and NaNs Annex G of C asks for.

use core::num::FpCategory;

/// A complex value as C returns it: a struct of two floats is passed in the
/// same registers as `_Complex` on `x86_64` and `aarch64`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Complex<T> {
    pub re: T,
    pub im: T,
}

macro_rules! complex_parts {
    ($float:ty, $bits:ty, $mant:expr, $bias:expr) => {
        impl Complex<$float> {
            /// The exponent of a finite non-zero x, subnormals included.
            pub(crate) fn exponent(x: $float) -> Option<i32> {
                if !x.is_finite() || x.classify() == FpCategory::Zero {
                    return None;
                }
                let bits: $bits = x.abs().to_bits();
                let field = i32::try_from(bits >> $mant).ok()?;
                if field != 0 {
                    return Some(field - $bias);
                }
                let top = i32::try_from(<$bits>::BITS - 1 - bits.leading_zeros()).ok()?;
                Some(top - ($bias - 1 + $mant))
            }

            /// x times 2^n, rounded once, as scalbn of musl does it.
            pub(crate) fn scale(mut x: $float, mut n: i32) -> $float {
                let pow2 = |e: i32| {
                    <$float>::from_bits(<$bits>::try_from(e + $bias).unwrap_or(0) << $mant)
                };
                // 2^bias up; 2^(1 - bias) and 2^(mant + 1) down, so a
                // result that lands subnormal is rounded once, at the end.
                for _ in 0..2 {
                    if n > $bias {
                        x *= pow2($bias);
                        n -= $bias;
                    } else if n < 1 - $bias {
                        x *= pow2(1 - $bias) * pow2($mant + 1);
                        n += $bias - $mant - 2;
                    }
                }
                x * pow2(n.clamp(1 - $bias, $bias))
            }

            /// The larger of x and y, and the other where one is NaN, as
            /// maxnum gives it, by comparison alone. `max` on f128 is a call
            /// to fmaxl, the libm function of the platform's long double,
            /// which is no f128 on macOS for arm: there it reads two doubles
            /// and the quotient came out NaN. No other libm call is made here.
            pub(crate) fn larger(x: $float, y: $float) -> $float {
                if x.is_nan() || (!y.is_nan() && y > x) {
                    y
                } else {
                    x
                }
            }

            /// 1 with the sign of x where x is infinite, else 0 with its sign.
            pub(crate) fn box_inf(x: $float) -> $float {
                let unit: $float = if x.is_infinite() { 1.0 } else { 0.0 };
                unit.copysign(x)
            }

            /// 0 with the sign of x where x is NaN, else x.
            pub(crate) fn nan_to_zero(x: $float) -> $float {
                let zero: $float = 0.0;
                if x.is_nan() {
                    zero.copysign(x)
                } else {
                    x
                }
            }

            pub(crate) fn product(a: $float, b: $float, c: $float, d: $float) -> Self {
                Self { re: a * c - b * d, im: a * d + b * c }
            }
        }
    };
}

complex_parts!(f32, u32, 23, 127);
complex_parts!(f64, u64, 52, 1023);
complex_parts!(f128, u128, 112, 16383);
