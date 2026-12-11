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
//! A whole frame of the neon city: the ground, every building in sight and
//! the street lamps drawn into the buffers, the lamps' pools on the ground,
//! then the wet streets, the bloom, the light pass
//! and the rain, into a picture scaled up whole onto the screen at a zoom
//! of 1, 2 or 4.

use alloc::vec::Vec;
use nonos_city::world::layout::block_origin;
use nonos_city::City;

use super::bloom::bloom;
use super::building::{spec, FLOOR, MOST};
use super::chunks::{key, Chunks, Key};
use super::crowd::crowd;
use super::furniture::furniture;
use super::gbuf::Gbuf;
use super::ground::tile;
use super::iso::{View, TILE};
use super::lamps::street_lights;
use super::light::compose;
use super::rain::rain;
use super::style::STYLES;
use super::tower::tower;
use super::wet::reflect;
use alloc::collections::BTreeSet;

pub struct Neon {
    pub g: Gbuf,
    pub chunks: Chunks,
    /// The lit picture, 0xFFRRGGBB.
    pub out: Vec<u32>,
    pub rain: bool,
}

/// Where building `id` stands: its plot middle, in units.
pub fn plot(city: &City, id: usize) -> (i64, i64) {
    let b = &city.buildings[id];
    let (bx, by) = block_origin(city.districts[b.district].block);
    ((bx + b.tile.0) as i64 * TILE + TILE / 2, (by + b.tile.1) as i64 * TILE + TILE / 2)
}

impl Neon {
    pub fn new() -> Neon {
        Neon { g: Gbuf::new(1, 1), chunks: Chunks::default(), out: Vec::new(), rain: true }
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
        for &t in &tiles {
            tile(&mut self.g, &view, t);
        }
        let tall = (MOST * FLOOR + 40) >> view.out;
        let near: BTreeSet<Key> =
            view.tiles(w as i64, h as i64, MOST * FLOOR).map(|(x, y)| key(x, y)).collect();
        let ids = near.iter().filter_map(|k| self.chunks.buildings.get(k)).flatten().copied();
        for id in ids {
            let (u, v) = plot(city, id);
            let (x, y) = view.at(u, v, 0);
            if x < -40 || x > w as i64 + 40 || y < -20 || y > h as i64 + tall {
                continue;
            }
            let s = spec(city, id, now, STYLES.len());
            tower(&mut self.g, &view, &s, (u, v), now);
        }
        furniture(&mut self.g, &view, &tiles, city.power.load_permille, now);
        super::hall::draw(&mut self.g, &view, city, now);
        super::plant::draw(&mut self.g, &view, city.power.load_permille, now);
        for p in crowd(city, now) {
            super::avatar::draw(&mut self.g, &view, &p);
        }
        street_lights(&mut self.g, &view, &tiles, city.power.load_permille, now);
        let wet = reflect(&self.g);
        let b = bloom(&self.g.emit, w, h);
        compose(&self.g, &b, &wet, &mut self.out);
        if self.rain {
            rain(&mut self.out, w, h, now);
        }
    }
}

impl Default for Neon {
    fn default() -> Neon {
        Neon::new()
    }
}
