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

//! Square root, sine, cosine, arc tangent, exponential, logarithm and
//! power without a standard library, by bit tricks and short polynomials,
//! accurate to well under a level of 8 bit colour.

/// Square root: a bit level first guess and two Newton steps.
pub fn sqrt(x: f32) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    let mut y = f32::from_bits((x.to_bits() >> 1) + 0x1FBD_1DF5);
    y = 0.5 * (y + x / y);
    0.5 * (y + x / y)
}

pub const PI: f32 = core::f32::consts::PI;

/// Sine, for any angle: reduced to a quarter turn, then a 9th order odd
/// polynomial.
pub fn sin(a: f32) -> f32 {
    let turns = a * (0.5 / PI);
    let mut r = (turns - floor(turns + 0.5)) * 2.0 * PI;
    /* Fold into a quarter turn either side, where the series is tight. */
    if r > 0.5 * PI {
        r = PI - r;
    } else if r < -0.5 * PI {
        r = -PI - r;
    }
    let r2 = r * r;
    r * (1.0 - r2 / 6.0 * (1.0 - r2 / 20.0 * (1.0 - r2 / 42.0 * (1.0 - r2 / 72.0))))
}

pub fn cos(a: f32) -> f32 {
    sin(a + 0.5 * PI)
}

/// The angle of (x, y), by a rational first guess on the octant.
pub fn atan2(y: f32, x: f32) -> f32 {
    let (ax, ay) = (x.abs(), y.abs());
    let a = ax.min(ay) / ax.max(ay).max(1e-9);
    let s = a * a;
    let mut r = ((-0.046_496_5 * s + 0.159_314_2) * s - 0.327_622_8) * s * a + a;
    if ay > ax {
        r = 0.5 * PI - r;
    }
    if x < 0.0 {
        r = PI - r;
    }
    if y < 0.0 {
        -r
    } else {
        r
    }
}

pub fn floor(x: f32) -> f32 {
    let t = x as i32 as f32;
    if t > x {
        t - 1.0
    } else {
        t
    }
}

/// e to the power `x`, as a power of two split into an exponent and a
/// fraction the polynomial covers.
pub fn exp(x: f32) -> f32 {
    let t = (x * core::f32::consts::LOG2_E).clamp(-126.0, 126.0);
    let i = floor(t);
    let f = t - i;
    let p = 1.0 + f * (core::f32::consts::LN_2 + f * (0.240_227 + f * (0.055_504 + f * 0.009_618)));
    p * f32::from_bits(((i as i32 + 127) as u32) << 23)
}

pub fn clamp01(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = clamp01((x - e0) / (e1 - e0));
    t * t * (3.0 - 2.0 * t)
}

/// `x` to the power `k`, for `x` from 0 to 1, by the exponential.
pub fn pow(x: f32, k: f32) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    exp(k * ln(x))
}

/// The natural logarithm, from the float exponent and a short series.
fn ln(x: f32) -> f32 {
    let bits = x.to_bits();
    let e = ((bits >> 23) & 0xFF) as i32 - 127;
    let m = f32::from_bits((bits & 0x007F_FFFF) | 0x3F80_0000);
    let y = (m - 1.0) / (m + 1.0);
    let y2 = y * y;
    e as f32 * core::f32::consts::LN_2
        + 2.0 * y * (1.0 + y2 / 3.0 + y2 * y2 / 5.0 + y2 * y2 * y2 / 7.0)
}
