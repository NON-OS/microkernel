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
//! Integer trigonometry for the street camera: a quarter-wave sine table
//! of 1024 steps, built at compile time from a Taylor series in fixed
//! point, so every architecture turns the camera by the same numbers.

/// A full turn, in angle units.
pub const TURN: i32 = 4096;
/// Sines and cosines are fractions of ONE.
pub const ONE: i64 = 1 << 16;

const STEPS: usize = (TURN / 4) as usize + 1;

const fn sin_q30(i: usize) -> i64 {
    // x = i/1024 * pi/2 in Q30, pi/2 = 1686629713 in Q30.
    let x = (i as i64 * 1_686_629_713) / 1024;
    let x2 = (x * x) >> 30;
    let mut term = x;
    let mut sum = x;
    let mut n = 1;
    while n < 9 {
        term = -((term * x2) >> 30) / ((2 * n) * (2 * n + 1));
        sum += term;
        n += 1;
    }
    sum
}

const fn table() -> [i32; STEPS] {
    let mut t = [0i32; STEPS];
    let mut i = 0;
    while i < STEPS {
        t[i] = (sin_q30(i) >> 14) as i32;
        i += 1;
    }
    t
}

static QUARTER: [i32; STEPS] = table();

/// sin(a) as a fraction of ONE, a in angle units.
pub fn sin(a: i32) -> i64 {
    let a = a.rem_euclid(TURN) as usize;
    let q = STEPS - 1;
    let v = match a / q {
        0 => QUARTER[a],
        1 => QUARTER[2 * q - a],
        2 => -QUARTER[a - 2 * q],
        _ => -QUARTER[4 * q - a],
    };
    v as i64
}

pub fn cos(a: i32) -> i64 {
    sin(a + TURN / 4)
}

/// A point or a direction in world units: x east, y up, z south.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct V3 {
    pub x: i64,
    pub y: i64,
    pub z: i64,
}

pub const fn v3(x: i64, y: i64, z: i64) -> V3 {
    V3 { x, y, z }
}

impl V3 {
    pub fn plus(self, o: V3) -> V3 {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }

    pub fn minus(self, o: V3) -> V3 {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }

    /// `self` scaled by `num / den`.
    pub fn scale(self, num: i64, den: i64) -> V3 {
        v3(self.x * num / den, self.y * num / den, self.z * num / den)
    }

    /// The point `t` of ONE of the way from `self` to `o`.
    pub fn lerp(self, o: V3, t: i64) -> V3 {
        self.plus(o.minus(self).scale(t, ONE))
    }
}
