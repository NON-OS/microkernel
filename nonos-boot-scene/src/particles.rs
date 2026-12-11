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

//! Dust in the light: a few motes drifting slowly through the beam behind
//! the mark, far out of focus, so they read as soft discs of light.

use crate::math::{cos, sin, v3, PI, V3};

pub const COUNT: u32 = 28;

/// A repeatable value in 0..1 for mote `i`, channel `k`.
pub fn hash(i: u32, k: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ k.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    (x >> 8) as f32 / 16_777_216.0
}

/// Mote `i` at time `t` seconds: where it is, and how bright.
pub fn mote(i: u32, t: f32) -> (V3, f32) {
    let a = hash(i, 1) * 2.0 * PI + t * (0.03 + 0.05 * hash(i, 2));
    let r = 0.8 + 2.6 * hash(i, 0);
    let y = (hash(i, 3) - 0.45) * 2.6 + 0.08 * sin(t * 0.4 + hash(i, 4) * 6.0);
    let p = v3(cos(a) * r, y, sin(a) * r * 0.6 + 0.4 + 1.6 * hash(i, 5));
    (p, 0.25 + 0.75 * hash(i, 6))
}
