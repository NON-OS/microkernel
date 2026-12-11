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
//! The sea round the city: wherever no ground or building was drawn, the
//! frame looks down onto open water at street level, the harbour water
//! carried out to the haze, so the city stands as an island and its edge
//! towers mirror in it. Worked per pixel back through the projection, so it
//! costs the same at every distance.

use alloc::vec::Vec;

use super::gbuf::{kind, Gbuf};
use super::harbour::water;
use super::iso::{depth, View};
use super::palette::{mix, scale, NIGHT};

/// Fills every pixel still showing sky with the sea under it.
pub fn sea(g: &mut Gbuf, view: &View) {
    for i in 0..g.w * g.h {
        if g.kind[i] == kind::SKY {
            let (depth, albedo, emit) = texel(view, i % g.w, i / g.w);
            (g.depth[i], g.kind[i], g.albedo[i], g.emit[i]) = (depth, kind::STREET, albedo, emit);
        }
    }
}

/// The sea at pixel (x, y) of `view`: its depth, albedo and glow.
fn texel(view: &View, x: usize, y: usize) -> (i32, u32, u32) {
    let k = view.step();
    // On the ground, a row is u + v = across and a column u - v = down.
    let (across, down) = ((y as i64 - view.oy) * k * 2, (x as i64 - view.ox) * k);
    let (u, v) = ((across + down) / 2, (across - down) / 2);
    let t = water(u, v);
    // Open water is calmer and darker than that of the harbour, and its crests go
    // out with distance before they shimmer.
    let emit = if view.out == 0 { scale(t.emit, 128) } else { 0 };
    (depth(u, v), mix(NIGHT, t.albedo, 150), emit)
}

/// The sea of one view and size, worked once and laid into each frame
/// sky after: it has no clock, so a frame of the same view shows the same
/// water, and `lay` gives the frame `sea` would.
#[derive(Default)]
pub struct Sea {
    key: Option<(i64, i64, u32, usize, usize)>,
    texels: Vec<(i32, u32, u32)>,
}

impl Sea {
    /// As `sea`, from the sea kept for `view` and `g` size, worked again
    /// only when either changes. With less `room` than a kept sea takes the
    /// sea is worked into the frame as `sea` does and nothing is kept.
    pub fn lay(&mut self, g: &mut Gbuf, view: &View, room: Option<usize>) {
        let key = (view.ox, view.oy, view.out, g.w, g.h);
        let need = g.w * g.h * core::mem::size_of::<(i32, u32, u32)>();
        if self.key != Some(key) && room.is_some_and(|r| r < need) {
            (self.texels, self.key) = (Vec::new(), None);
            return sea(g, view);
        }
        if self.key != Some(key) {
            self.texels.clear();
            self.texels.extend((0..g.w * g.h).map(|i| texel(view, i % g.w, i / g.w)));
            self.key = Some(key);
        }
        // Zipped, not indexed: no bounds check a pixel, over every pixel.
        let px = g
            .kind
            .iter_mut()
            .zip(g.depth.iter_mut())
            .zip(g.albedo.iter_mut().zip(g.emit.iter_mut()));
        for (((k, d), (a, e)), &(depth, albedo, emit)) in px.zip(&self.texels) {
            if *k == kind::SKY {
                (*d, *k, *a, *e) = (depth, kind::STREET, albedo, emit);
            }
        }
    }
}
