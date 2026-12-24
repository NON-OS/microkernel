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
//! Which buildings the view can see, in the order they are drawn, and
//! each drawn where it stands: a finished one from its kept sprite, one
//! still rising floor by floor (tower.rs).

use super::building::{landmark, spec, Spec, FLOOR, MOST};
use super::chunks::{key, Chunks, Key};
use super::gbuf::Gbuf;
use super::iso::View;
use super::render::plot;
use super::style::STYLES;
use super::tower::tower;
use super::tower_kept::{keeps, Kept};
use alloc::vec::Vec;
use nonos_city::world::layout::BLOCK;
use nonos_city::City;

/// A building in view: its spec at this moment and the middle of its footprint.
pub type Placed = (Spec, (i64, i64));

/// Every building on the chunks the view can see over a `w` by `h` frame,
/// in the order they are drawn.
pub fn placed(
    view: &View,
    (w, h): (i64, i64),
    city: &City,
    chunks: &Chunks,
    clocks: (u64, u64),
) -> Vec<Placed> {
    placed_in(&in_sight(view, (w, h), MOST * FLOOR), view, (w, h), city, chunks, clocks)
}

/// As `placed`, over the chunks `near` already found in sight.
pub fn placed_in(
    near: &[Key],
    view: &View,
    (w, h): (i64, i64),
    city: &City,
    chunks: &Chunks,
    clocks: (u64, u64),
) -> Vec<Placed> {
    let tall = (MOST * FLOOR + 40) >> view.out;
    let mut out = Vec::new();
    for &id in near.iter().filter_map(|k| chunks.buildings.get(k)).flatten() {
        let (u, v) = plot(city, id);
        let (x, y) = view.at(u, v, 0);
        if x < -40 || x > w + 40 || y < -20 || y > h + tall {
            continue;
        }
        let s = spec(city, id, clocks, STYLES.len());
        let first =
            chunks.buildings.get(&key_of(city, id)).and_then(|ids| ids.first()) == Some(&id);
        out.push((if first { landmark(s) } else { s }, (u, v)));
    }
    out
}

/// The chunks of the tiles `view.tiles` gives, each once, in the order of
/// their keys. Along a row of tiles tx grows by one and ty falls by one a
/// tile, so the key holds until either crosses into the next chunk: the row is
/// walked a run of one key at a time, not a tile at a time, and the keys of
/// the runs sorted are the set of the key of every tile. Stood far back the
/// runs are many and their chunks few, so the keys are sorted and each kept
/// once whenever they double past the last count: the list holds about
/// twice the chunks in sight, never a key for each run.
pub fn in_sight(view: &View, (w, h): (i64, i64), tall: i64) -> Vec<Key> {
    let b = BLOCK as i64;
    let mut near: Vec<Key> = Vec::new();
    let mut bound = COMPACT;
    for (s, d0, d1) in view.rows(w, h, tall) {
        let first = d0 + (s + d0).rem_euclid(2);
        if first > d1 {
            continue;
        }
        let (tx, ty, n) = ((s + first) / 2, (s - first) / 2, (d1 - first) / 2 + 1);
        let mut i = 0;
        while i < n {
            let (x, y) = (tx + i, ty - i);
            let k = key(x, y);
            if near.last() != Some(&k) {
                near.push(k);
                if near.len() >= bound {
                    near.sort_unstable();
                    near.dedup();
                    bound = (2 * near.len()).max(COMPACT);
                }
            }
            i += (b - x.rem_euclid(b)).min(y.rem_euclid(b) + 1);
        }
    }
    near.sort_unstable();
    near.dedup();
    near.shrink_to_fit();
    near
}

/// The fewest keys `in_sight` gathers before it first keeps each once.
const COMPACT: usize = 4096;

/// The buildings `placed`, each drawn where it stands: a finished one laid
/// from its kept sprite (tower_kept.rs).
pub fn towers(g: &mut Gbuf, view: &View, placed: &[Placed], kept: &mut Kept, deco: u64) {
    for (s, at) in placed {
        if keeps(s) {
            kept.lay(g, view, s, *at, deco);
        } else {
            tower(g, view, s, *at, deco);
        }
    }
}

/// The chunk building `id` stands in.
fn key_of(city: &City, id: usize) -> Key {
    let (x, y) =
        nonos_city::world::layout::block_origin(city.districts[city.buildings[id].district].block);
    key(x as i64, y as i64)
}
