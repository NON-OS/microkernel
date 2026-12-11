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
//! bloom and the light pass.

use alloc::vec::Vec;
use nonos_city::{world::layout::block_origin, City};

use super::chunks::Chunks;
use super::crowd::crowd;
use super::furniture::furniture;
use super::gbuf::Gbuf;
use super::iso::{View, TILE};
use super::lamps::street_lights;

pub struct Neon {
    pub g: Gbuf,
    pub chunks: Chunks,
    /// The lit picture, 0xFFRRGGBB.
    pub out: Vec<u32>,
    /// Whether the picture softens toward its top and bottom.
    pub focus: bool,
    /// What `out` was lit from, so only what changed is lit again (relight.rs).
    pub lit: super::relight::Relight,
    /// The names and the agents the last frame showed, where it put them,
    /// for the ASCII look to set over the type (marks.rs).
    pub names: Vec<super::marks::Mark>,
    pub agents: Vec<super::marks::Agent>,
    /// The finished towers, kept drawn (tower_kept.rs), and the still
    /// scene they stand in (still.rs).
    pub kept: super::tower_kept::Kept,
    pub still: super::still::Still,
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
            focus: true,
            lit: super::relight::Relight::default(),
            names: Vec::new(),
            agents: Vec::new(),
            kept: super::tower_kept::Kept::default(),
            still: super::still::Still::default(),
        }
    }

    /// Draws `city` at `now` into a `w` by `h` picture with world point
    /// `centre` in its middle, the view `out` halves back. Decoration moves
    /// with `now` too, as a replay draws it.
    pub fn render(
        &mut self,
        city: &City,
        now: u64,
        centre: (i64, i64),
        out: u32,
        w: usize,
        h: usize,
    ) {
        self.render_with(city, (now, now), centre, out, w, h);
    }

    /// As `render`, with what the records say drawn at `now` and decoration
    /// (window flicker, drones, vents, steam, conduits, lamps, the hall
    /// pulse) at `deco`, a clock of its own. A `deco` that stands still draws
    /// a city in which nothing moves but what the records changed.
    pub fn render_with(
        &mut self,
        city: &City,
        (now, deco): (u64, u64),
        centre: (i64, i64),
        out: u32,
        w: usize,
        h: usize,
    ) {
        if self.g.w != w || self.g.h != h {
            self.g = Gbuf::new(w, h);
            self.out = alloc::vec![0; w * h];
            self.lit.forget();
        }
        let view = View::centred(centre.0, centre.1, (w as i64 / 2, h as i64 / 2), out);
        self.chunks.update(city);
        let chunks = &self.chunks;
        let tiles: Vec<(i64, i64)> =
            view.tiles(w as i64, h as i64, 0).filter(|&(x, y)| chunks.ground(x, y)).collect();
        let placed = super::tower::placed(&view, (w as i64, h as i64), city, chunks, (now, deco));
        // The still scene from its kept copy (still.rs), or drawn afresh.
        let ground = |g: &mut Gbuf, v: &View| super::ground::ground(g, v, &tiles);
        let (done, rising) = super::still::finished(&placed);
        if !self.still.lay(&mut self.g, &view, &done, &mut self.kept, ground) {
            self.g.clear();
            ground(&mut self.g, &view);
            super::tower::towers(&mut self.g, &view, &done, &mut self.kept, deco);
        }
        super::tower::towers(&mut self.g, &view, &rising, &mut self.kept, deco);
        self.kept.sweep();
        furniture(&mut self.g, &view, &tiles, city.power.load_permille, deco);
        super::hall::draw(&mut self.g, &view, city, deco);
        super::harbour::draw(&mut self.g, &view, &city.ships, now);
        super::plant::draw(&mut self.g, &view, city.power.load_permille, deco);
        let people = crowd(city, now);
        for p in &people {
            super::avatar::draw(&mut self.g, &view, p);
        }
        self.agents = super::marks::agents(&people, &view);
        self.names = super::marks::names(city, &view);
        street_lights(&mut self.g, &view, &tiles, city.power.load_permille, deco);
        self.still.sea.lay(&mut self.g, &view, self.kept.room);
        self.lit.light(&self.g, self.focus, &mut self.out);
    }
}

impl Default for Neon {
    fn default() -> Neon {
        Neon::new()
    }
}
