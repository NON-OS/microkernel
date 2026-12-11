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

//! One frame of the boot scene into an ARGB buffer: the mark marched and
//! shaded, floating in the cipher field with a soft cyan light behind it,
//! the lens passes, a vignette and fine grain, then the motes of dust.

use alloc::vec;

use crate::beat::{stage, Moment, Staging};
use crate::look::Look;
use crate::math::{exp, sqrt, v3, V3};
use crate::ray::{march, shade};

const EYE: V3 = v3(0.0, 0.10, -3.9);
const FOCAL: f32 = 2.9;

/// The camera ray through pixel (x, y) of a `w` by `h` frame.
pub fn ray(x: f32, y: f32, w: u32, h: u32) -> V3 {
    let s = 2.0 / h as f32;
    let (u, v) = ((x - w as f32 * 0.5) * s, (h as f32 * 0.5 - y) * s);
    let f = (v3(0.0, -0.10, 0.0) - EYE).norm();
    let r = v3(f.z, 0.0, -f.x).norm();
    let up = v3(f.y * r.z - f.z * r.y, f.z * r.x - f.x * r.z, f.x * r.y - f.y * r.x);
    (f * FOCAL + r * u + up * v).norm()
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

/// The light behind the mark: a soft cyan bloom on black.
fn backlight(look: &Look, x: f32, y: f32, w: u32, h: u32) -> V3 {
    let (dx, dy) = ((x - w as f32 * 0.5) / h as f32, (h as f32 * 0.47 - y) / h as f32);
    let r2 = dx * dx * 0.7 + dy * dy;
    look.light * (exp(-r2 * 14.0) * 0.022 * look.halo + exp(-r2 * 60.0) * 0.03 * look.halo)
}

/// The colour along the ray through (x, y), linear light, and the part of
/// it that is backlight seen past the mark, which the rays stream from.
fn pixel(st: &Staging, x: f32, y: f32, w: u32, h: u32) -> (V3, V3) {
    let rd = ray(x, y, w, h);
    let hit = march(&st.pose, EYE, rd);
    let back = backlight(&st.look, x, y, w, h);
    let (c, shine) = if hit.on_mark {
        (shade(&st.pose, &st.look, EYE + rd * hit.t, rd), v3(0.0, 0.0, 0.0))
    } else {
        let f = crate::cipher::Field {
            look: &st.look,
            eye: EYE,
            t: st.t,
            reveal: st.reveal,
            data: st.data,
            px_angle: 2.0 / h as f32 / FOCAL,
        };
        let code = crate::cipher::field(&f, rd);
        (back + code, back + code * 0.6)
    };
    ((c + st.look.light * (hit.glow * st.look.halo * 0.012)) * st.lit, shine * st.lit)
}

/// Linear light to an 8 bit channel: exposure, a soft shoulder, gamma 2.
pub fn tone(v: f32) -> u32 {
    let v = v * 1.35;
    let m = v / (1.0 + v);
    (sqrt(m) * 255.0 + 0.5).clamp(0.0, 255.0) as u32
}

/// Draw the scene at moment `m` into the `w` by `h` ARGB frame whose rows
/// are `stride` pixels apart, one ray for every `step` by `step` block.
pub fn render(px: &mut [u32], stride: usize, w: u32, h: u32, step: u32, m: &Moment<'_>) {
    let st = stage(m);
    let step = step.max(1);
    let (wu, hu) = (w as usize, h as usize);
    let mut hdr = vec![v3(0.0, 0.0, 0.0); wu * hu];
    let mut shine = vec![v3(0.0, 0.0, 0.0); wu * hu];
    for by in (0..h).step_by(step as usize) {
        for bx in (0..w).step_by(step as usize) {
            let (x, y) = (bx as f32 + 0.5 * step as f32, by as f32 + 0.5 * step as f32);
            let (c, s) = pixel(&st, x, y, w, h);
            for yy in by..(by + step).min(h) {
                let row = yy as usize * wu;
                hdr[row + bx as usize..row + (bx + step).min(w) as usize].fill(c);
                shine[row + bx as usize..row + (bx + step).min(w) as usize].fill(s);
            }
        }
    }
    crate::post::finish(&mut hdr, &shine, wu, hu, w as f32 * 0.5, h as f32 * 0.47, st.look.energy);
    for y in 0..h {
        for x in 0..w {
            let c =
                hdr[y as usize * wu + x as usize] * crate::post::vignette(x as f32, y as f32, w, h);
            let g = (crate::particles::hash(x ^ (y << 16), m.t_ms / 33) - 0.5) * 0.0016;
            px[y as usize * stride + x as usize] =
                0xFF00_0000 | tone(c.x + g) << 16 | tone(c.y + g) << 8 | tone(c.z + g);
        }
    }
    crate::sprites::draw(px, stride, w, h, &st, m.t_ms as f32 / 1000.0);
}
