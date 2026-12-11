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
//! Drawing frame after frame: the backdrop (sky, slabs, lamps) changes only
//! when the frame size or the blocks of the city do, so it is drawn once into
//! a layer and copied under each frame. What comes out is exactly what
//! `render` draws (city_proofs holds the two equal).

use alloc::vec::Vec;

use super::frame::Frame;
use super::iso::Camera;
use super::scene::{backdrop, blocks, objects};
use crate::world::City;

/// The most pixels a layer is kept for, 16 MiB of them: a 2560x1440 frame
/// and anything smaller. A larger frame has its backdrop drawn into it each
/// time, as `render` does, so a 4K window never asks the heap for a second
/// buffer the size of the frame.
pub const LAYER_MAX: usize = 4 << 20;

#[derive(Default)]
pub struct Renderer {
    layer: Vec<u32>,
    /// The width, height and blocks the layer was drawn for.
    drawn_for: Option<(i32, i32, u32)>,
}

impl Renderer {
    pub fn new() -> Renderer {
        Renderer::default()
    }

    /// Draws `city` at `now` into `f`.
    pub fn render(&mut self, city: &City, now: u64, f: &mut Frame) -> Camera {
        self.render_with(city, now, now, f)
    }

    /// As `render`, with decoration on its own clock (`scene::render_with`).
    /// The backdrop comes from the layer when one is held for this size, and
    /// is drawn into the frame when the frame is over `LAYER_MAX` or the heap
    /// has no room for its layer: the picture is the same either way.
    pub fn render_with(&mut self, city: &City, now: u64, deco: u64, f: &mut Frame) -> Camera {
        let (w, h) = (f.width(), f.height());
        let cam = Camera::fit(blocks(city), w, h);
        let key = (w, h, blocks(city));
        if self.drawn_for != Some(key) {
            self.lay(key, &cam);
        }
        if self.drawn_for == Some(key) {
            f.copy_rows(&self.layer);
        } else {
            backdrop(f, &cam, key.2);
        }
        objects(city, (now, deco), f, &cam);
        cam
    }

    /// The bytes the layer holds: none once a frame is past `LAYER_MAX`.
    pub fn layer_bytes(&self) -> usize {
        self.layer.capacity() * 4
    }

    /// Draws the layer for `key`, letting the old one go first so a resize
    /// never holds two. Leaves none when the frame is too large for one or
    /// the heap has no room.
    fn lay(&mut self, key: (i32, i32, u32), cam: &Camera) {
        self.layer = Vec::new();
        self.drawn_for = None;
        let n = (key.0 as usize).saturating_mul(key.1 as usize);
        if n > LAYER_MAX || self.layer.try_reserve_exact(n).is_err() {
            return;
        }
        self.layer.resize(n, 0);
        if let Some(mut layer) =
            Frame::new(&mut self.layer, key.0 as usize, key.0 as u32, key.1 as u32)
        {
            backdrop(&mut layer, cam, key.2);
        }
        self.drawn_for = Some(key);
    }
}
