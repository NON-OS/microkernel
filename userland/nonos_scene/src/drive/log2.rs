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

/// log2 of x, 0 for x at or below 1.
pub fn log2(x: f64) -> f64 {
    if x <= 1.0 {
        return 0.0;
    }
    // log2 by exponent, then the mantissa taken to [sqrt(1/2), sqrt(2))
    // and the atanh series: log2(m) = (2 / ln 2)(z + z^3/3 + z^5/5 + z^7/7),
    // z = (m - 1) / (m + 1), |z| < 0.172, within 1e-7.
    let bits = x.to_bits();
    let mut exp = ((bits >> 52) & 0x7ff) as i64 - 1023;
    let mut m = f64::from_bits((bits & ((1u64 << 52) - 1)) | (1023u64 << 52));
    if m > core::f64::consts::SQRT_2 {
        m *= 0.5;
        exp += 1;
    }
    let z = (m - 1.0) / (m + 1.0);
    let z2 = z * z;
    exp as f64
        + 2.0 * core::f64::consts::LOG2_E * z * (1.0 + z2 * (1.0 / 3.0 + z2 * (0.2 + z2 / 7.0)))
}

pub fn min(a: f64, b: f64) -> f64 {
    if a < b {
        a
    } else {
        b
    }
}

pub fn max(a: f64, b: f64) -> f64 {
    if a > b {
        a
    } else {
        b
    }
}
