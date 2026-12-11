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

use alloc::vec;
use alloc::vec::Vec;

use super::frame::Frame;
use super::iso::Camera;
use super::scene::{backdrop, blocks, objects};
use crate::world::City;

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

    pub fn render(&mut self, city: &City, now: u64, f: &mut Frame) -> Camera {
        let (w, h) = (f.width(), f.height());
        let cam = Camera::fit(blocks(city), w, h);
        let key = (w, h, blocks(city));
        if self.drawn_for != Some(key) {
            self.layer = vec![0; (w * h) as usize];
            if let Some(mut layer) = Frame::new(&mut self.layer, w as usize, w as u32, h as u32) {
                backdrop(&mut layer, &cam, key.2);
            }
            self.drawn_for = Some(key);
        }
        f.copy_rows(&self.layer);
        objects(city, now, f, &cam);
        cam
    }
}
