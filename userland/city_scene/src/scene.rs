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
//! A whole street frame: the backdrop, the people, the lamps' light over
//! them and the markers over the agents, seen from where the camera keeps
//! the user in the middle and the ends of the street on screen. The street is
//! laid out again only when the city gains a building or a district.

use alloc::vec::Vec;
use nonos_city::City;

use super::art::Art;
use super::backdrop::{backdrop, lamps};
use super::canvas::Canvas;
use super::figures::{figures, markers, MARK};
use super::people::{agents, Figure, Owner};
use super::street::{lay, Street};
use super::view::View;

/// How far over the picture foot the feet stand when nothing covers the
/// foot of the picture: the terminal.
pub const BELOW: i64 = 24;

/// The row the feet stand on in a picture `h` tall, `below` rows over its
/// foot, but never so low that a head would leave the top.
pub fn ground(h: usize, below: i64) -> i64 {
    (h as i64 - below).max(64)
}

/// The x of the street at the left edge of the picture: the user in the middle, the
/// ends kept on screen, a street narrower than the picture centred.
pub fn camera(x: i64, w: usize, len: i64) -> i64 {
    let w = w as i64;
    if w >= len {
        return (len - w) / 2;
    }
    (x - w / 2).clamp(0, len - w)
}

pub struct Scene {
    pub art: Art,
    pub canvas: Canvas,
    pub street: Street,
    /// The buildings and districts the street was laid for.
    laid: (usize, usize),
    /// The agents as last drawn, and the camera then.
    pub figures: Vec<Figure>,
    pub cam: i64,
    /// How far over the picture foot the catwalk runs, so that a display
    /// laid over the foot of the screen leaves the feet of the people in sight.
    pub below: i64,
}

impl Scene {
    pub fn new() -> Scene {
        let art = Art::load();
        Scene {
            art,
            canvas: Canvas::new(1, 1),
            street: Street::default(),
            laid: (usize::MAX, 0),
            figures: Vec::new(),
            cam: 0,
            below: BELOW,
        }
    }

    fn lay_out(&mut self, city: &City) {
        let now = (city.buildings.len(), city.districts.len());
        if self.laid == now {
            return;
        }
        let widths: Vec<i64> = self.art.towers.iter().map(|t| t.fw() as i64).collect();
        let mut by_height: Vec<usize> = (0..widths.len()).collect();
        by_height.sort_by_key(|&k| (self.art.towers[k].h, k));
        self.street = lay(city, &widths, &by_height);
        self.laid = now;
    }

    /// Draws the street at `now` as it stands around `owner` into a picture
    /// `w` by `h` street pixels. The figures' strides move with `now` too, as
    /// a replay draws them.
    pub fn render(&mut self, city: &City, now: u64, owner: &Owner, w: usize, h: usize) {
        self.render_with(city, (now, now), owner, w, h);
    }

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

impl Default for Scene {
    fn default() -> Scene {
        Scene::new()
    }
}
