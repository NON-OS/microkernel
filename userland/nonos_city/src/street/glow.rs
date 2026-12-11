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
//! Light in the street: a glow in the air at a world point, round and
//! sized by its distance, and a pool of light on the ground, flattened as
//! the ground is seen. Either lights only what stands behind it, and only
//! the rows and runs inside its shape are visited.

use super::camera::{Camera, NEAR};
use super::target::{Ink, Target, IZ_ONE};
use super::trig::{cos, sin, ONE, V3};

/// The largest a glow is drawn, in pixels from its middle.
const MOST: i64 = 360;

fn isqrt(n: i64) -> i64 {
    if n <= 0 {
        return 0;
    }
    let mut x = n;
    let mut y = (x + 1) / 2;
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}

/// An ellipse of light `rx` by `ry` pixels about (cx, cy), at `iz`.
fn ellipse(
    t: &mut Target,
    (cx, cy): (i64, i64),
    (rx, ry): (i64, i64),
    iz: i64,
    ink: Ink,
    alpha: u32,
) {
    let (rx, ry) = (rx.clamp(1, MOST), ry.clamp(1, MOST));
    for dy in (-ry).max(-cy)..=ry.min(t.height() as i64 - 1 - cy) {
        let half = rx * isqrt((ry * ry - dy * dy) * 4096) / (ry * 64);
        let row = dy * dy * 256 / (ry * ry);
        for dx in (-half).max(-cx)..=half.min(t.width() as i64 - 1 - cx) {
            let d = dx * dx * 256 / (rx * rx) + row;
            if d < 256 {
                let fall = (256 - d) as u32;
                t.ink_at((cx + dx) as i32, (cy + dy) as i32, iz, ink, alpha * fall * fall / 65536);
            }
        }
    }
}

/// A glow `r` world units wide at `at`, `alpha` of 256 at its middle.
pub fn project_glow(t: &mut Target, cam: &Camera, at: V3, r: i64, c: u32, alpha: u32) {
    let v = cam.view(at);
    if v.z < NEAR {
        return;
    }
    let (sx, sy, z) = cam.project(v);
    let rp = r * cam.focal / z;
    ellipse(t, (sx >> 4, sy >> 4), (rp, rp), IZ_ONE / z, Ink::Light(c), alpha);
}

/// A pool of light `r` wide on the ground at `at`.
pub fn pool(t: &mut Target, cam: &Camera, at: V3, r: i64, c: u32, alpha: u32) {
    on_ground(t, cam, at, r, Ink::Light(c), alpha);
}

/// The soft shadow `r` wide a person casts on the ground at `at`.
pub fn shadow(t: &mut Target, cam: &Camera, at: V3, r: i64, alpha: u32) {
    on_ground(t, cam, at, r, Ink::Shade, alpha);
}

/// An ellipse on the ground `r` wide at `at`: as wide as a glow there, and
/// as tall as the ground between its near and far edges looks.
fn on_ground(t: &mut Target, cam: &Camera, at: V3, r: i64, ink: Ink, alpha: u32) {
    let (s, k) = (sin(cam.yaw), cos(cam.yaw));
    let edge = |by: i64| at.plus(super::trig::v3(s * by / ONE, 0, k * by / ONE));
    let (near, far, mid) = (cam.view(edge(-r)), cam.view(edge(r)), cam.view(at));
    if far.z < NEAR || mid.z < NEAR {
        return;
    }
    let (sx, _, z) = cam.project(mid);
    let top = cam.project(far).1 >> 4;
    let bottom = if near.z < NEAR { t.height() as i64 + MOST } else { cam.project(near).1 >> 4 };
    // The pool lights the ground as far forward as its near edge, and not
    // what stands nearer than that.
    let iz = IZ_ONE / near.z.max(NEAR);
    let (cx, cy) = (sx >> 4, (top + bottom) / 2);
    ellipse(t, (cx, cy), (r * cam.focal / z, (bottom - top) / 2), iz, ink, alpha);
}
