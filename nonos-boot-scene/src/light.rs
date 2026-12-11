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

//! How the mark is lit: the studio it reflects, the surface record a pixel
//! of it keeps (baked once), and the colour that record takes under a look.

use crate::look::Look;
use crate::math::{exp, pow, v3, V3};
use crate::ray::{normal, occlusion, shadow};
use crate::solid::Pose;

/// The studio the mark reflects: a long softbox overhead, a tall one to the
/// left, a cyan strip behind, black elsewhere.
pub fn studio(look: &Look, r: V3) -> V3 {
    let (white, back) = studio_parts(r);
    v3(white, white, white * 1.04) + look.light * (back * (0.6 + 1.2 * look.energy))
}

/// The studio along `r` in its two parts: the white of the softboxes and
/// the card, and the cyan strip behind before its colour and strength.
pub fn studio_parts(r: V3) -> (f32, f32) {
    let soft = |v: f32, e0: f32, e1: f32| ((v - e0) / (e1 - e0)).clamp(0.0, 1.0);
    let top = soft(r.y, 0.50, 0.80) * soft(0.75 - r.x.abs(), 0.0, 0.25) * 2.6;
    /* A large dim card behind the camera, brighter toward its top: the
    sheen across the faces. */
    let card = soft(-r.z, 0.5, 0.9) * (0.010 + 0.05 * soft(r.y, -0.4, 0.7));
    let left =
        soft(-r.x, 0.55, 0.80) * soft(0.45 - r.y.abs(), 0.0, 0.2) * soft(-r.z, -0.2, 0.3) * 0.9;
    let back = soft(r.z, 0.55, 0.85) * soft(0.5 - r.y.abs(), 0.0, 0.3);
    (top + left + card, back)
}

/// What lighting needs of a point on the mark, worked out once: where it
/// reflects to, how much it reflects, how open and how lit by the key it
/// is, how much of the inlay it carries, and where it lies across the face
/// for a sweep.
#[derive(Clone, Copy, Debug)]
pub struct Surf {
    pub r: V3,
    pub fres: f32,
    pub ao: f32,
    pub key: f32,
    pub inlay: f32,
    pub across: f32,
}

pub fn surface(pose: &Pose, p: V3, rd: V3) -> Surf {
    let n = normal(pose, p);
    let cosi = (-rd.dot(n)).clamp(0.0, 1.0);
    let key_dir = v3(-0.55, 0.65, -0.52).norm();
    let q = pose.local(p);
    /* The inlay: a hairline of light set in from the outline, on the faces. */
    let inlay = if q.z.abs() > crate::solid::DEPTH - 0.004 {
        let d = (crate::solid::glyph(q.x, q.y) + 0.034) / 0.0045;
        exp(-d * d)
    } else {
        0.0
    };
    Surf {
        r: rd - n * (2.0 * rd.dot(n)),
        fres: 0.04 + 0.96 * pow(1.0 - cosi, 5.0),
        ao: occlusion(pose, p, n),
        key: n.dot(key_dir).max(0.0) * shadow(pose, p + n * 0.004, key_dir),
        inlay,
        across: q.x * 0.8 + q.y * 0.6,
    }
}

/// The colour of a point of the mark under `look`: black polished glass
/// reflecting the studio, the inlay, and a sweep of light when a beat runs.
pub fn light(s: &Surf, look: &Look) -> V3 {
    let diffuse = look.body * (0.15 + 0.85 * s.key);
    let mut c = diffuse * s.ao + studio(look, s.r) * (s.fres * s.ao);
    c = c + look.light * (s.inlay * (0.9 + 2.2 * look.energy));
    if let Some(at) = look.sweep {
        let b = (s.across - at) / 0.16;
        c = c + v3(1.0, 1.0, 1.0) * (exp(-b * b) * s.fres.max(0.12) * 1.4);
    }
    c
}
