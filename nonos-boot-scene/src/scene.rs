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

//! The camera, the light behind the mark, the tone curve, and a whole
//! frame drawn in one call: baked (bake.rs), then lit (frame.rs).

use crate::beat::Moment;
use crate::math::{exp, sqrt, v3, V3};

pub const EYE: V3 = v3(0.0, 0.10, -3.9);
pub const FOCAL: f32 = 2.9;

/// The camera: where it looks, its right and its up, worked out once.
#[derive(Clone, Copy)]
pub struct Cam {
    pub f: V3,
    pub r: V3,
    pub up: V3,
}

pub fn cam() -> Cam {
    let f = (v3(0.0, -0.10, 0.0) - EYE).norm();
    let r = v3(f.z, 0.0, -f.x).norm();
    let up = v3(f.y * r.z - f.z * r.y, f.z * r.x - f.x * r.z, f.x * r.y - f.y * r.x);
    Cam { f, r, up }
}

impl Cam {
    /// The direction through pixel (x, y) of a `w` by `h` frame, not made
    /// unit length: enough to meet a plane, at no square root.
    pub fn dir(&self, x: f32, y: f32, w: u32, h: u32) -> V3 {
        let s = 2.0 / h as f32;
        let (u, v) = ((x - w as f32 * 0.5) * s, (h as f32 * 0.5 - y) * s);
        self.f * FOCAL + self.r * u + self.up * v
    }
}

/// The camera ray through pixel (x, y) of a `w` by `h` frame.
pub fn ray(x: f32, y: f32, w: u32, h: u32) -> V3 {
    cam().dir(x, y, w, h).norm()
}

/// Where a world point lands on the frame, and its depth.
pub fn project(p: V3, w: u32, h: u32) -> Option<(f32, f32, f32)> {
    let f = (v3(0.0, -0.10, 0.0) - EYE).norm();
    let r = v3(f.z, 0.0, -f.x).norm();
    let up = v3(f.y * r.z - f.z * r.y, f.z * r.x - f.x * r.z, f.x * r.y - f.y * r.x);
    let d = p - EYE;
    let z = d.dot(f);
    if z < 0.2 {
        return None;
    }
    let s = FOCAL / z * h as f32 * 0.5;
    Some((w as f32 * 0.5 + d.dot(r) * s, h as f32 * 0.5 - d.dot(up) * s, z))
}

/// The light behind the mark, a soft bloom on black: its shape at pixel
/// (x, y), before the colour and strength a beat gives it.
pub fn backlight_shape(x: f32, y: f32, w: u32, h: u32) -> f32 {
    let (dx, dy) = ((x - w as f32 * 0.5) / h as f32, (h as f32 * 0.47 - y) / h as f32);
    let r2 = dx * dx * 0.7 + dy * dy;
    exp(-r2 * 14.0) * 0.022 + exp(-r2 * 60.0) * 0.03
}

/// The tone curve as a table: 4096 steps of linear light from 0 to 4.
pub struct Tone([u8; 4096]);

impl Tone {
    pub fn new() -> Tone {
        let mut t = [0u8; 4096];
        for (i, e) in t.iter_mut().enumerate() {
            *e = tone(i as f32 / 1024.0) as u8;
        }
        Tone(t)
    }

    pub fn of(&self, v: f32) -> u32 {
        if v >= 4.0 {
            return tone(v);
        }
        self.0[(v.max(0.0) * 1024.0) as usize] as u32
    }
}

impl Default for Tone {
    fn default() -> Self {
        Self::new()
    }
}

/// Linear light to an 8 bit channel: exposure, a soft shoulder, gamma 2.
pub fn tone(v: f32) -> u32 {
    let v = v * 1.35;
    let m = v / (1.0 + v);
    (sqrt(m) * 255.0 + 0.5).clamp(0.0, 255.0) as u32
}

/// Draw the scene at moment `m` into the `w` by `h` ARGB frame whose rows
/// are `stride` pixels apart: the mark baked for the size, then the frame.
/// A caller drawing many frames bakes once and calls frame.rs itself.
pub fn render(px: &mut [u32], stride: usize, w: u32, h: u32, m: &Moment<'_>) {
    let baked = crate::bake::bake(w, h);
    let atlas = crate::atlas::Atlas::build();
    crate::frame::frame(&baked, &atlas, px, stride, m);
}
