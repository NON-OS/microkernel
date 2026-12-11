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
//! The world in chunks: every block of the city is a chunk holding the
//! buildings on it, so a frame visits only the chunks in sight however
//! large the city grows, and ground is laid only where the city stands,
//! with a ring of street round it. Rebuilt when the city gains a building.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;
use nonos_city::world::layout::{block_origin, BLOCK, FIRST_DISTRICT};
use nonos_city::City;

/// The place of a chunk: the corner of its block, in tiles over the side of the block.
pub type Key = (i64, i64);

#[derive(Default)]
pub struct Chunks {
    pub used: BTreeSet<Key>,
    pub buildings: BTreeMap<Key, Vec<usize>>,
    /// The buildings and blocks they were built for.
    built: (usize, u32),
}

/// The chunk tile (tx, ty) lies in.
pub fn key(tx: i64, ty: i64) -> Key {
    (tx.div_euclid(BLOCK as i64), ty.div_euclid(BLOCK as i64))
}

impl Chunks {
    pub fn update(&mut self, city: &City) {
        let now = (city.buildings.len(), city.next_block.max(FIRST_DISTRICT));
        if self.built == now {
            return;
        }
        self.used.clear();
        self.buildings.clear();
        for b in 0..now.1 {
            let (x, y) = block_origin(b);
            self.used.insert(key(x as i64, y as i64));
        }
        for (id, b) in city.buildings.iter().enumerate() {
            let (x, y) = block_origin(city.districts[b.district].block);
            self.buildings.entry(key(x as i64, y as i64)).or_default().push(id);
        }
        self.built = now;
    }

    /// Whether ground tile (tx, ty) is in the city or the street round it:
    /// the street of a block runs along its own east and south edges, so the
    /// street on a block west and north is that of its neighbour.
    pub fn ground(&self, tx: i64, ty: i64) -> bool {
        let (kx, ky) = key(tx, ty);
        let last = BLOCK as i64 - 1;
        let (east, south) =
            (tx.rem_euclid(BLOCK as i64) == last, ty.rem_euclid(BLOCK as i64) == last);
        let used = |dx: i64, dy: i64| self.used.contains(&(kx + dx, ky + dy));
        used(0, 0) || (east && used(1, 0)) || (south && used(0, 1)) || (east && south && used(1, 1))
    }

    /// Whether chunk `k` can show in a `w` by `h` picture through `view`.
    pub fn near(&self, view: &super::iso::View, k: Key, w: usize, h: usize) -> bool {
        let side = BLOCK as i64 * super::iso::TILE;
        let corners = [(0, 0), (side, 0), (0, side), (side, side)]
            .map(|(a, b)| view.at(k.0 * side + a, k.1 * side + b, 0));
        let (x0, x1) = (
            corners.iter().map(|c| c.0).min().unwrap_or(0),
            corners.iter().map(|c| c.0).max().unwrap_or(0),
        );
        let (y0, y1) = (
            corners.iter().map(|c| c.1).min().unwrap_or(0),
            corners.iter().map(|c| c.1).max().unwrap_or(0),
        );
        x1 >= 0 && x0 < w as i64 && y1 >= -200 && y0 < h as i64 + 40
    }
}
