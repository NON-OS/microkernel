// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Contrast between two tokens, as WCAG 2 defines it, in fixed point: the
//! ratio times 100. Used by the tests that hold every text token legible on
//! the grounds it is drawn on.

/// An sRGB channel to linear light, times 10000, by the WCAG formula.
fn linear(c: u32) -> u64 {
    let s = c as u64 * 10_000 / 255;
    if s <= 393 {
        s * 10_000 / 129_200
    } else {
        /* ((s + 0.055) / 1.055) ^ 2.4, by exp of 12/5 through integer powers:
        x^2.4 = x^2 * x^0.4, x^0.4 = fifth root of x^2. */
        let x = (s + 550) * 10_000 / 10_550; /* x in 1e-4 units */
        let x2 = x * x / 10_000;
        x2 * root5(x2) / 10_000
    }
}

/// The fifth root of `v` in 1e-4 units, by bisection.
fn root5(v: u64) -> u64 {
    let (mut lo, mut hi) = (0u64, 10_000u64);
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let p = (0..4).fold(mid, |acc, _| acc * mid / 10_000);
        if p <= v {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    lo
}

/// Relative luminance of an ARGB colour, times 10000.
pub fn luminance(argb: u32) -> u64 {
    let (r, g, b) = ((argb >> 16) & 0xFF, (argb >> 8) & 0xFF, argb & 0xFF);
    (2126 * linear(r) + 7152 * linear(g) + 722 * linear(b)) / 10_000
}

/// The contrast ratio of two colours, times 100: 2100 is 21:1.
pub fn ratio(a: u32, b: u32) -> u64 {
    let (la, lb) = (luminance(a), luminance(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 500) * 100 / (lo + 500)
}
