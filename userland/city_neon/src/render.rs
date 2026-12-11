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
//! A whole frame of the neon city: the ground, the harbour, the sea, every building
//! and figure in sight drawn into the buffers, then the wet streets, the
//! bloom, the light pass and the rain.

use alloc::vec::Vec;
use nonos_city::world::layout::block_origin;
use nonos_city::City;

use super::bloom::bloom;
use super::chunks::{key, Chunks, Key};
use super::crowd::crowd;
use super::furniture::furniture;
use super::gbuf::Gbuf;
use super::ground::{street, tile};
use super::iso::{View, TILE};
use super::lamps::street_lights;
use super::light::compose;
use super::rain::rain;
use super::wet::reflect;

pub struct Neon {
    pub g: Gbuf,
    pub chunks: Chunks,
    /// The lit picture, 0xFFRRGGBB.
    pub out: Vec<u32>,
    pub rain: bool,
    /// Whether the picture softens toward its top and bottom.
    pub focus: bool,
}

/// Where building `id` stands: its plot middle, in units.
pub fn plot(city: &City, id: usize) -> (i64, i64) {
    let b = &city.buildings[id];
    let (bx, by) = block_origin(city.districts[b.district].block);
    ((bx + b.tile.0) as i64 * TILE + TILE / 2, (by + b.tile.1) as i64 * TILE + TILE / 2)
}

impl Neon {
    pub fn new() -> Neon {
        Neon {
            g: Gbuf::new(1, 1),
            chunks: Chunks::default(),
            out: Vec::new(),
            rain: true,
            focus: true,
        }
    }

    /// Draws `city` at `now` into a `w` by `h` picture with world point
    /// `centre` in its middle, the view `out` halves back.
    pub fn render(
        &mut self,
        city: &City,
        now: u64,
        centre: (i64, i64),
        out: u32,
        w: usize,
        h: usize,
    ) {
        if self.g.w != w || self.g.h != h {
            self.g = Gbuf::new(w, h);
            self.out = alloc::vec![0; w * h];
        }
        self.g.clear();
        let view = View::centred(centre.0, centre.1, (w as i64 / 2, h as i64 / 2), out);
        self.chunks.update(city);
        let chunks = &self.chunks;
        let tiles: Vec<(i64, i64)> =
            view.tiles(w as i64, h as i64, 0).filter(|&(x, y)| chunks.ground(x, y)).collect();
        let harbour = super::harbour::chunk();
        for &t in &tiles {
            if key(t.0, t.1) == harbour && !street(t.0, t.1) {
                super::harbour::tile(&mut self.g, &view, t, now);
            } else {
                tile(&mut self.g, &view, t);
            }
        }
        super::tower::towers(&mut self.g, &view, city, &self.chunks, now);
        furniture(&mut self.g, &view, &tiles, city.power.load_permille, now);
        super::hall::draw(&mut self.g, &view, city, now);
        super::harbour::draw(&mut self.g, &view, &city.ships, now);
        super::plant::draw(&mut self.g, &view, city.power.load_permille, now);
        let near = |k: &Key| self.chunks.near(&view, *k, w, h);
        let blocks: Vec<Key> = self.chunks.used.iter().copied().filter(near).collect();
        super::traffic::traffic(&mut self.g, &view, &blocks, now);
        super::drones::drones(&mut self.g, &view, &blocks, now);
        super::drones::walkers(&mut self.g, &view, &blocks, now);
        for p in crowd(city, now) {
            super::avatar::draw(&mut self.g, &view, &p);
        }
        street_lights(&mut self.g, &view, &tiles, city.power.load_permille, now);
        super::sea::sea(&mut self.g, &view, now);
        let wet = reflect(&self.g);
        let b = bloom(&self.g.emit, w, h);
        compose(&self.g, &b, &wet, &mut self.out);
        if self.rain {
            rain(&mut self.out, w, h, now);
        }
        if self.focus {
            super::focus::focus(&mut self.out, w, h);
        }
    }
}

impl Default for Neon {
    fn default() -> Neon {
        Neon::new()
    }
}
