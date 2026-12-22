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
//! One frame of Street: the street laid out again if the city grew, the
//! camera kept on the user, then the backdrop, the figures, the lamps and
//! the markers over the agents; and where each marker shows (scene.rs holds
//! the canvas and the street they are drawn on).

use alloc::vec::Vec;
use nonos_city::City;

use super::backdrop::{backdrop, lamps};
use super::canvas::Canvas;
use super::figures::{figures, markers, MARK};
use super::people::{agents, Owner};
use super::scene::{camera, ground, Scene};
use super::view::View;

impl Scene {
    /// As `render`, with where each figure stands drawn at the records'
    /// clock `now` and its running stride at `deco`, a clock of its own.
    pub fn render_with(
        &mut self,
        city: &City,
        (now, deco): (u64, u64),
        owner: &Owner,
        w: usize,
        h: usize,
    ) {
        self.lay_out(city);
        if self.canvas.w != w || self.canvas.h != h {
            self.canvas = Canvas::new(w.max(1), h.max(1));
        }
        let g = ground(h, self.below);
        self.cam = camera(owner.at(), w, self.street.len);
        self.figures = agents(city, &self.street, now);
        let (c, v) = (&mut self.canvas, View { cam: self.cam, ground: g });
        backdrop(c, &self.art, city, &self.street, v);
        figures(c, &self.art, city, &self.figures, owner, deco, v);
        lamps(c, &self.art, &self.street, v);
        markers(c, city, &self.figures, v);
    }

    /// Where each agent in the picture shows its marker, in street pixels
    /// of the picture, with its place in the list of the city.
    pub fn marks(&self) -> Vec<(i64, i64, usize)> {
        let g = ground(self.canvas.h, self.below);
        self.figures
            .iter()
            .map(|f| (f.x - self.cam, g - MARK, f.agent))
            .filter(|&(x, _, _)| (0..self.canvas.w as i64).contains(&x))
            .collect()
    }
}
