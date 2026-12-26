// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::complex::{__divdc3, __divsc3, __divtc3, __muldc3, __mulsc3, __multc3};
use crate::complex_parts::Complex;

const INF: f64 = f64::INFINITY;
const NAN: f64 = f64::NAN;

fn infinite(z: Complex<f64>) -> bool {
    z.re.is_infinite() || z.im.is_infinite()
}

#[test]
fn a_finite_product_and_quotient_are_the_plain_ones() {
    assert_eq!(__muldc3(1.0, 2.0, 3.0, 4.0), Complex { re: -5.0, im: 10.0 });
    assert_eq!(__mulsc3(1.0, 2.0, 3.0, 4.0), Complex { re: -5.0, im: 10.0 });
    assert_eq!(__divdc3(-5.0, 10.0, 3.0, 4.0), Complex { re: 1.0, im: 2.0 });
    assert_eq!(__divsc3(-5.0, 10.0, 3.0, 4.0), Complex { re: 1.0, im: 2.0 });
}

#[test]
fn an_infinite_factor_with_a_nan_part_gives_an_infinite_product() {
    assert!(infinite(__muldc3(INF, NAN, 2.0, 0.0)));
    assert!(infinite(__muldc3(2.0, 0.0, NAN, INF)));
    assert!(__mulsc3(f32::INFINITY, f32::NAN, 2.0, 0.0).re.is_infinite());
}

#[test]
fn partial_products_that_overflow_give_an_infinite_product() {
    assert!(infinite(__muldc3(1e300, 1e300, 1e300, NAN)));
}

#[test]
fn a_product_of_nan_alone_stays_nan() {
    let z = __muldc3(NAN, 0.0, 1.0, 0.0);
    assert!(z.re.is_nan() && z.im.is_nan());
}

#[test]
fn a_nonzero_value_over_zero_is_infinite() {
    assert_eq!(__divdc3(1.0, 1.0, 0.0, 0.0), Complex { re: INF, im: INF });
    assert_eq!(__divdc3(1.0, 1.0, -0.0, 0.0), Complex { re: -INF, im: -INF });
}

#[test]
fn an_infinite_value_over_a_finite_one_is_infinite() {
    assert!(infinite(__divdc3(INF, NAN, 2.0, 1.0)));
}

#[test]
fn a_finite_value_over_an_infinite_one_is_zero() {
    let z = __divdc3(1.0, 1.0, INF, 0.0);
    assert_eq!((z.re, z.im), (0.0, 0.0));
}

#[test]
fn a_divisor_whose_square_overflows_is_scaled_first() {
    let z = __divdc3(1e300, 1e300, 1e300, 1e300);
    assert_eq!((z.re, z.im), (1.0, 0.0));
    let z = __divdc3(1e-300, 1e-300, 1e-300, 1e-300);
    assert_eq!((z.re, z.im), (1.0, 0.0));
}

#[test]
fn the_exponent_and_scaling_hold_at_the_ends_of_the_range() {
    assert_eq!(Complex::<f64>::exponent(f64::MIN_POSITIVE), Some(-1022));
    assert_eq!(Complex::<f64>::exponent(f64::from_bits(1)), Some(-1074));
    assert_eq!(Complex::<f32>::exponent(f32::from_bits(1)), Some(-149));
    assert_eq!(Complex::<f64>::exponent(0.0), None);
    assert_eq!(Complex::<f64>::exponent(INF), None);
    let bits = |x: f64| x.to_bits();
    assert_eq!(bits(Complex::<f64>::scale(1.0, -1074)), 1);
    assert_eq!(bits(Complex::<f64>::scale(f64::from_bits(1), 2097)), bits(2f64.powi(1023)));
    assert_eq!(Complex::<f32>::scale(1.0, 127).to_bits(), 2f32.powi(127).to_bits());
    assert_eq!(bits(Complex::<f64>::scale(3.0, -1)), bits(1.5));
}

#[test]
fn the_long_double_helpers_give_the_same_answers() {
    assert_eq!(__multc3(1.0, 2.0, 3.0, 4.0), Complex { re: -5.0, im: 10.0 });
    assert_eq!(__divtc3(1e300, 1e300, 1e300, 1e300), Complex { re: 1.0, im: 0.0 });
    assert!(__multc3(f128::INFINITY, f128::NAN, 2.0, 0.0).re.is_infinite());
    assert!(__divtc3(1.0, 1.0, 0.0, 0.0).re.is_infinite());
    assert_eq!(Complex::<f128>::exponent(f128::from_bits(1)), Some(-16494));
}

#[test]
fn the_larger_magnitude_is_taken_as_maxnum_takes_it() {
    for (x, y) in [(1.0, 2.0), (2.0, 1.0), (3.0, f64::NAN), (f64::NAN, 3.0), (INF, 1.0)] {
        let got = Complex::<f64>::larger(x, y);
        assert_eq!(got.to_bits(), x.max(y).to_bits(), "{x} {y}");
    }
    assert!(Complex::<f64>::larger(f64::NAN, f64::NAN).is_nan());
    // maxnum may give either zero; the divisor is scaled by a magnitude.
    assert_eq!(Complex::<f64>::larger(-0.0, 0.0), 0.0);
    let big: f128 = 1e300;
    assert_eq!(Complex::<f128>::larger(big, 1.0), big);
    assert_eq!(Complex::<f128>::larger(f128::NAN, big), big);
    assert_eq!(Complex::<f128>::larger(big, f128::NAN), big);
    assert!(Complex::<f128>::larger(f128::NAN, f128::NAN).is_nan());
}

/// The long double helpers make no libm call: f128 `max` and its kind call
/// the libm of the platform's long double, which is no f128 on macOS for
/// arm (fmaxl there reads two doubles), and the quotient came out NaN.
#[test]
fn the_helpers_call_no_libm_function() {
    let src = [include_str!("complex.rs"), include_str!("complex_parts.rs")];
    for text in src {
        for line in text.lines().filter(|l| !l.trim_start().starts_with("//")) {
            for call in [".max(", ".min(", ".sqrt(", ".powi(", ".powf(", ".hypot(", ".mul_add("] {
                assert!(!line.contains(call), "{call} in: {line}");
            }
        }
    }
}
