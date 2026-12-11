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

//! One ray through the scene: marched to the mark, shaded with a key light,
//! a cyan rim light behind, fresnel and ambient occlusion, and the glow the
//! ray gathers as it passes close to the mark on its way.

use crate::look::Look;
use crate::math::{exp, pow, v3, V3};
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

pub fn march(pose: &Pose, ro: V3, rd: V3) -> Hit {
    let (mut t, mut glow) = (0.0f32, 0.0f32);
    for _ in 0..STEPS {
        let d = mark(pose, ro + rd * t);
        glow += 0.010 / (0.012 + d * d * 30.0);
        if d < HIT {
            return Hit { t, on_mark: true, glow };
        }
        t += d * 0.9;
        if t > FAR {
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
fn occlusion(pose: &Pose, p: V3, n: V3) -> f32 {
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

/// The studio the mark reflects: a long softbox overhead, a tall one to the
/// left, a cyan strip behind, black elsewhere.
pub fn studio(look: &Look, r: V3) -> V3 {
    let soft = |v: f32, e0: f32, e1: f32| ((v - e0) / (e1 - e0)).clamp(0.0, 1.0);
    let top = soft(r.y, 0.50, 0.80) * soft(0.75 - r.x.abs(), 0.0, 0.25) * 2.6;
    /* A large dim card behind the camera, brighter toward its top: the
    sheen across the faces. */
    let card = soft(-r.z, 0.5, 0.9) * (0.010 + 0.05 * soft(r.y, -0.4, 0.7));
    let left =
        soft(-r.x, 0.55, 0.80) * soft(0.45 - r.y.abs(), 0.0, 0.2) * soft(-r.z, -0.2, 0.3) * 0.9;
    let back = soft(r.z, 0.55, 0.85) * soft(0.5 - r.y.abs(), 0.0, 0.3);
    let white = top + left + card;
    v3(white, white, white * 1.04) + look.light * (back * (0.6 + 1.2 * look.energy))
}

/// The colour of the mark at `p`, seen along `rd`: black polished glass
/// reflecting the studio, and a thin line of light inlaid in its face.
pub fn shade(pose: &Pose, look: &Look, p: V3, rd: V3) -> V3 {
    let n = normal(pose, p);
    let cosi = (-rd.dot(n)).clamp(0.0, 1.0);
    let fres = 0.04 + 0.96 * pow(1.0 - cosi, 5.0);
    let r = rd - n * (2.0 * rd.dot(n));
    let ao = occlusion(pose, p, n);
    let key = v3(-0.55, 0.65, -0.52).norm();
    let diffuse =
        look.body * (0.15 + 0.85 * n.dot(key).max(0.0) * shadow(pose, p + n * 0.004, key));
    let mut c = diffuse * ao + studio(look, r) * (fres * ao);
    /* The inlay: a hairline of light set in from the outline, on the faces. */
    let q = pose.local(p);
    if q.z.abs() > crate::solid::DEPTH - 0.004 {
        let d = (crate::solid::glyph(q.x, q.y) + 0.034) / 0.0045;
        c = c + look.light * (exp(-d * d) * (0.9 + 2.2 * look.energy));
    }
    /* A beat: a band of light sweeping across the face, as a lamp passes. */
    if let Some(at) = look.sweep {
        let b = (q.x * 0.8 + q.y * 0.6 - at) / 0.16;
        c = c + v3(1.0, 1.0, 1.0) * (exp(-b * b) * fres.max(0.12) * 1.4);
    }
    c
}
