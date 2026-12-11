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
use super::gbuf::Gbuf;
use super::ground::tile;
use super::iso::{View, TILE};
use super::lamps::{burn, lamp_at, pole, pool};
use super::light::compose;
use super::rain::rain;
use super::style::STYLES;
use super::tower::tower;
use super::wet::reflect;

pub struct Neon {
    pub g: Gbuf,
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
        Neon { g: Gbuf::new(1, 1), out: Vec::new(), rain: true }
    }

    /// Draws `city` at `now` into a `w` by `h` picture with world point
    /// `centre` in its middle.
    pub fn render(&mut self, city: &City, now: u64, centre: (i64, i64), w: usize, h: usize) {
        if self.g.w != w || self.g.h != h {
            self.g = Gbuf::new(w, h);
            self.out = alloc::vec![0; w * h];
        }
        self.g.clear();
        let view = View::centred(centre.0, centre.1, (w as i64 / 2, h as i64 / 2));
        let tiles: Vec<(i64, i64)> = view.tiles(w as i64, h as i64, 0).collect();
        for &t in &tiles {
            tile(&mut self.g, &view, t);
        }
        let tall = MOST * FLOOR + 40;
        for id in 0..city.buildings.len() {
            let (u, v) = plot(city, id);
            let (x, y) = view.at(u, v, 0);
            if x < -40 || x > w as i64 + 40 || y < -20 || y > h as i64 + tall {
                continue;
            }
            let s = spec(city, id, now, STYLES.len());
            tower(&mut self.g, &view, &s, (u, v), now);
        }
        let mut lit = Vec::new();
        for &(tx, ty) in &tiles {
            if let Some(at) = lamp_at(tx, ty) {
                let k = burn(at.0, at.1, city.power.load_permille, now);
                pole(&mut self.g, &view, at, k);
                lit.push((at, k));
            }
        }
        for (at, k) in lit {
            pool(&mut self.g, &view, at, k);
        }
        let wet = reflect(&self.g);
        let b = bloom(&self.g.emit, w, h);
        compose(&self.g, &b, &wet, &mut self.out);
        if self.rain {
            rain(&mut self.out, w, h, now);
        }
    }

    /// The picture `k` times larger into `px` (`stride` words a row, `w` by
    /// `h`), its top left at (ox, oy).
    pub fn present(
        &self,
        px: &mut [u32],
        stride: usize,
        (w, h): (usize, usize),
        (ox, oy): (usize, usize),
        k: usize,
    ) {
        let k = k.max(1);
        for y in oy..(oy + self.g.h * k).min(h) {
            let src = &self.out[(y - oy) / k * self.g.w..][..self.g.w];
            let Some(dst) = px.get_mut(y * stride..y * stride + w) else { return };
            for x in ox..(ox + self.g.w * k).min(w) {
                dst[x] = src[(x - ox) / k];
            }
        }
    }
}

impl Default for Neon {
    fn default() -> Neon {
        Neon::new()
    }
}
