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
//! One frame of the neon look: the still scene laid from its kept copy or
//! drawn afresh, the towers still rising, then the street furniture, the
//! hall, the harbour, the plant, the crowd and the lamps, and the light
//! pass over what changed (render.rs holds the buffers it draws into).

use alloc::vec::Vec;
use nonos_city::City;

use super::crowd::crowd;
use super::furniture::furniture;
use super::gbuf::Gbuf;
use super::iso::View;
use super::lamps::street_lights;
use super::render::Neon;

impl Neon {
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
