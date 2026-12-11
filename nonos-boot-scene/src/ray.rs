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

//! One ray through the scene: marched to the mark, shaded with a key light,
//! a cyan rim light behind, fresnel and ambient occlusion, and the glow the
//! ray gathers as it passes close to the mark on its way.

use crate::math::{v3, V3};
use crate::solid::{mark, Pose};

const STEPS: u32 = 72;
const FAR: f32 = 9.0;
const HIT: f32 = 0.0015;

/// What a ray found: where it stopped, whether on the mark, and its glow.
pub struct Hit {
    pub t: f32,
    pub on_mark: bool,
    pub glow: f32,
}

/// The sphere the mark always lies inside, risen or not: rays that miss it
/// are not marched at all.
const BOUND: f32 = 1.75;

pub fn march(pose: &Pose, ro: V3, rd: V3) -> Hit {
    let b = ro.dot(rd);
    let disc = b * b - (ro.dot(ro) - BOUND * BOUND);
    if disc <= 0.0 {
        return Hit { t: FAR, on_mark: false, glow: 0.0 };
    }
    let root = crate::math::sqrt(disc);
    let (mut t, end) = ((-b - root).max(0.0), (-b + root).min(FAR));
    let mut glow = 0.0f32;
    for _ in 0..STEPS {
        let d = mark(pose, ro + rd * t);
        glow += 0.010 / (0.012 + d * d * 30.0);
        if d < HIT {
            return Hit { t, on_mark: true, glow };
        }
        t += d * 0.9;
        if t > end {
            break;
        }
    }
    Hit { t, on_mark: false, glow }
}

/// The surface normal, from four samples at the corners of a tetrahedron.
pub fn normal(pose: &Pose, p: V3) -> V3 {
    let e = 0.0015;
    let k = [v3(1.0, -1.0, -1.0), v3(-1.0, -1.0, 1.0), v3(-1.0, 1.0, -1.0), v3(1.0, 1.0, 1.0)];
    k.iter().fold(v3(0.0, 0.0, 0.0), |n, &d| n + d * mark(pose, p + d * e)).norm()
}

/// How open the space above `p` along `n` is: 1 open, toward 0 in a crease.
pub fn occlusion(pose: &Pose, p: V3, n: V3) -> f32 {
    let mut o = 0.0;
    for i in 1..=4 {
        let h = 0.03 * i as f32;
        o += (h - mark(pose, p + n * h)) / (i as f32);
    }
    (1.0 - 4.0 * o).clamp(0.2, 1.0)
}

/// A soft shadow toward the light: how much of it reaches `p`.
pub fn shadow(pose: &Pose, p: V3, l: V3) -> f32 {
    let (mut t, mut s) = (0.02f32, 1.0f32);
    for _ in 0..24 {
        let d = mark(pose, p + l * t);
        s = s.min(10.0 * d / t);
        if s < 0.02 {
            break;
        }
        t += d.clamp(0.02, 0.3);
    }
    s.clamp(0.0, 1.0)
}
