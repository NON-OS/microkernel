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
//! `kernels::fused::fma`, the one of the attention rounding for a * b + c, is
//! the correctly rounded fused multiply-add: checked against an exact
//! reference over random inputs of every exponent and the edge cases
//! (subnormals, infinities, NaN, signed zeros, halfway sums, cancellation,
//! overflow). The reference: a * b is exact in f64 (two 24-bit
//! significands); the rounding error of the sum in f64 is exact by TwoSum; the
//! sum rounds to f32 as the exact value does except when it lands on the
//! midpoint of two f32 values, where the sign of the error decides.

use super::fused_fma_ref::{check, reference};
use crate::rng::Rng;

#[test]
fn fused_fma_is_correctly_rounded_at_the_edges() {
    let (tie, min) = (2f32.powi(-24), f32::from_bits(1));
    let specials = [
        0.0,
        -0.0,
        1.0,
        -1.0,
        min,
        -min,
        f32::MIN_POSITIVE,
        f32::MAX,
        -f32::MAX,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
        1e-30,
        3.5e-39,
        1.5,
        2f32.powi(64),
    ];
    for a in specials {
        for b in specials {
            for c in specials {
                check(a, b, c);
            }
        }
    }
    let up = 1.0 + 2f32.powi(-23);
    let cases = [
        (2f32.powi(-12), 2f32.powi(-12), 1.0), // a tie: to even, 1
        (up, tie, 1.0),                        // just above a tie: up
        (1.0 - tie, tie, 1.0),                 // just below a tie: 1
        (2f32.powi(-12), 2f32.powi(-12), up),  // a tie from an odd value: up
        (-(2f32.powi(-12)), 2f32.powi(-12), -1.0),
        (up, -tie, -1.0),
        (1.0, min, -min),                           // an exact zero, positive
        (-0.0, 1.0, -0.0),                          // negative zeros: negative
        (min, 0.5, 0.0),                            // a subnormal tie: to even, 0
        (min, 1.5, 0.0),                            // a subnormal tie: to even, 2 min
        (f32::MAX, 1.0, f32::MAX * 2f32.powi(-25)), // the overflow tie
        (2f32.powi(64), 2f32.powi(64), -f32::MAX),
    ];
    for (a, b, c) in cases {
        check(a, b, c);
        check(-a, b, -c);
    }
}

/// A sum f64 rounds onto an f32 midpoint, the exact value below it: a
/// naive f64 sum then f32 rounding gives the wrong neighbor, the reference
/// and `fma` the right one.
#[test]
fn fused_fma_does_not_round_twice() {
    let up = 1.0 + 2f32.powi(-23);
    let (a, b, c) = (2f32.powi(-24) * up, 1.0 - 2f32.powi(-23), up);
    let naive = (a as f64 * b as f64 + c as f64) as f32;
    assert_eq!(reference(a, b, c), up);
    assert_ne!(naive, up);
    check(a, b, c);
    check(-a, b, -c);
}

#[test]
fn fused_fma_is_correctly_rounded_on_random_inputs() {
    let mut r = Rng(0x0f3a);
    for k in 0..4_000_000u32 {
        let (a, b) = (f32::from_bits(r.next() as u32), f32::from_bits(r.next() as u32));
        let c = match k % 4 {
            // Any bits: every exponent, NaNs and infinities included.
            0 => f32::from_bits(r.next() as u32),
            // Near the product: cancellation, the error terms exact.
            1 => -(a * b) * (1.0 + r.f() * 2f32.powi(-20)),
            // The range of the attention.
            2 => r.f() * 8.0,
            // The rounded value of the product, so the sum is its rounding error.
            _ => -(a * b),
        };
        let (a, b) = if k % 4 == 2 { (r.f() * 4.0, r.f() * 4.0) } else { (a, b) };
        check(a, b, c);
    }
}
