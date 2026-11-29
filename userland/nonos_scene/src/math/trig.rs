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

//! Sine and cosine without libm: the argument is reduced to [-pi, pi] and a
//! degree-7 odd polynomial is used, within 2e-4, finer than a limb swing on
//! a character grid can show.

use core::f32::consts::PI;

pub fn sin(x: f32) -> f32 {
    let tau = 2.0 * PI;
    let mut x = x - tau * ((x / tau) as i64 as f32);
    if x > PI {
        x -= tau;
    } else if x < -PI {
        x += tau;
    }
    // Fold onto [-pi/2, pi/2], where the polynomial is accurate.
    if x > PI / 2.0 {
        x = PI - x;
    } else if x < -PI / 2.0 {
        x = -PI - x;
    }
    let x2 = x * x;
    x * (1.0 - x2 / 6.0 * (1.0 - x2 / 20.0 * (1.0 - x2 / 42.0)))
}

pub fn cos(x: f32) -> f32 {
    sin(x + PI / 2.0)
}
