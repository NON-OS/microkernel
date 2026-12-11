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

//! The Ø as a solid: the brand mark (nonos-brand-spec, mark.rs), an
//! elliptical ring and a flat ended slash, extruded to a slab with a fine
//! rounded bevel, as a signed distance field. A pose turns it, and for the
//! opening it rises out of the dark.

use crate::math::{cos, sin, sqrt, v3, V3};

/// The ring: radii to the middle of its stroke, and the stroke.
pub const RING_RX: f32 = 0.70;
pub const RING_RY: f32 = 0.80;
pub const STROKE: f32 = 0.23;
/// The slash: its ends and half its width.
pub const SLASH_A: (f32, f32) = (0.78, 0.90);
pub const SLASH_B: (f32, f32) = (-0.78, -0.90);
pub const SLASH_HALF: f32 = 0.105;
/// Half the depth of the slab, and the radius of its bevel.
pub const DEPTH: f32 = 0.11;
pub const BEVEL: f32 = 0.022;

#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub yaw: f32,
    pub pitch: f32,
    /// How far the mark has risen into place, 0 to 1.
    pub assembled: f32,
}

impl Pose {
    pub fn local(&self, p: V3) -> V3 {
        let (cy, sy, cp, sp) = (cos(self.yaw), sin(self.yaw), cos(self.pitch), sin(self.pitch));
        let q = v3(cy * p.x + sy * p.z, p.y, -sy * p.x + cy * p.z);
        let q = v3(q.x, cp * q.y - sp * q.z, sp * q.y + cp * q.z);
        q + v3(0.0, (1.0 - self.assembled) * 0.35, 0.0)
    }

    pub fn world(&self, q: V3) -> V3 {
        let q = q - v3(0.0, (1.0 - self.assembled) * 0.35, 0.0);
        let (cy, sy, cp, sp) = (cos(self.yaw), sin(self.yaw), cos(self.pitch), sin(self.pitch));
        let p = v3(q.x, cp * q.y + sp * q.z, -sp * q.y + cp * q.z);
        v3(cy * p.x - sy * p.z, p.y, sy * p.x + cy * p.z)
    }
}

/// Signed distance in the plane to the outline of the mark.
pub fn glyph(x: f32, y: f32) -> f32 {
    let (ex, ey) = (x / RING_RX, y / RING_RY);
    let k = sqrt(ex * ex + ey * ey);
    let g = sqrt(ex * ex / (RING_RX * RING_RX) + ey * ey / (RING_RY * RING_RY)).max(1e-4);
    let ring = (k * (k - 1.0) / g).abs() - STROKE * 0.5;
    let (dx, dy) = (SLASH_B.0 - SLASH_A.0, SLASH_B.1 - SLASH_A.1);
    let len = sqrt(dx * dx + dy * dy);
    let (ux, uy) = (dx / len, dy / len);
    let (px, py) = (x - (SLASH_A.0 + SLASH_B.0) * 0.5, y - (SLASH_A.1 + SLASH_B.1) * 0.5);
    let along = (px * ux + py * uy).abs() - len * 0.5;
    let across = (px * uy - py * ux).abs() - SLASH_HALF;
    let (ox, oy) = (along.max(0.0), across.max(0.0));
    let slash = sqrt(ox * ox + oy * oy) + along.max(across).min(0.0);
    ring.min(slash)
}

/// Distance from a world point to the posed, extruded, bevelled mark.
pub fn mark(pose: &Pose, p: V3) -> f32 {
    let q = pose.local(p);
    let d2 = glyph(q.x, q.y) + BEVEL;
    let dz = q.z.abs() - DEPTH + BEVEL;
    let (ox, oz) = (d2.max(0.0), dz.max(0.0));
    sqrt(ox * ox + oz * oz) + d2.max(dz).min(0.0) - BEVEL
}
