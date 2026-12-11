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
//! Faces into pixels: a quad in the world is taken into view space, cut at
//! the near plane, projected and filled as a fan of triangles; a face seen
//! from behind is not drawn. An oriented box is six such faces, turned to
//! any heading, which is what buildings and bodies are made of.

use super::camera::Camera;
use super::clip::{clip_near, Corner};
use super::raster::{triangle, Projected, Surface};
use super::target::{Target, IZ_ONE};
use super::trig::{cos, sin, v3, ONE, V3};

/// The corners of a face in the world, wound clockwise as seen from outside,
/// with the surface coordinates of each.
pub fn quad(t: &mut Target, cam: &Camera, corners: [V3; 4], uv: [(i64, i64); 4], s: &impl Surface) {
    let poly: [Corner; 4] =
        core::array::from_fn(|i| Corner { p: cam.view(corners[i]), u: uv[i].0, v: uv[i].1 });
    let cut = clip_near(&poly);
    if cut.len() < 3 {
        return;
    }
    let proj: alloc::vec::Vec<Projected> = cut
        .iter()
        .map(|c| {
            let (x, y, z) = cam.project(c.p);
            let iz = IZ_ONE / z;
            Projected { x, y, iz, uz: c.u * iz, vz: c.v * iz }
        })
        .collect();
    for i in 1..proj.len() - 1 {
        triangle(t, [proj[0], proj[i], proj[i + 1]], s);
    }
}

/// A box standing on `base`, half `hx` wide and `hz` deep before it is
/// turned by `yaw`, `h` tall.
#[derive(Debug, Clone, Copy)]
pub struct OBox {
    pub base: V3,
    pub hx: i64,
    pub hz: i64,
    pub h: i64,
    pub yaw: i32,
}

impl OBox {
    /// The four ground corners, then the four roof corners, going round.
    pub fn corners(&self) -> [V3; 8] {
        let (s, c) = (sin(self.yaw), cos(self.yaw));
        let turn = |x: i64, z: i64| v3((x * c + z * s) / ONE, 0, (z * c - x * s) / ONE);
        let ring =
            [(-self.hx, -self.hz), (self.hx, -self.hz), (self.hx, self.hz), (-self.hx, self.hz)];
        core::array::from_fn(|i| {
            let (x, z) = ring[i % 4];
            self.base.plus(turn(x, z)).plus(v3(0, if i < 4 { 0 } else { self.h }, 0))
        })
    }
}

/// The four walls of the box, each with its own surface, and its roof.
pub fn obox(t: &mut Target, cam: &Camera, b: &OBox, walls: [&dyn Surface; 4], roof: &dyn Surface) {
    let k = b.corners();
    let widths = [2 * b.hx, 2 * b.hz, 2 * b.hx, 2 * b.hz];
    for i in 0..4 {
        let (a, n) = (i, (i + 1) % 4);
        let w = widths[i];
        let face = [k[a], k[n], k[n + 4], k[a + 4]];
        quad(t, cam, face, [(0, 0), (w, 0), (w, b.h), (0, b.h)], &Dyn(walls[i]));
    }
    quad(t, cam, [k[4], k[5], k[6], k[7]], [(0, 0); 4], &Dyn(roof));
}

/// A surface behind a reference, so faces of one box can differ.
struct Dyn<'a>(&'a dyn Surface);

impl Surface for Dyn<'_> {
    fn at(&self, u: i64, v: i64) -> u32 {
        self.0.at(u, v)
    }

    fn varies(&self) -> bool {
        self.0.varies()
    }
}
