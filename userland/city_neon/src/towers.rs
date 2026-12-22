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
use alloc::collections::BTreeSet;
use alloc::vec::Vec;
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
    let tall = (MOST * FLOOR + 40) >> view.out;
    let near: BTreeSet<Key> = view.tiles(w, h, MOST * FLOOR).map(|(x, y)| key(x, y)).collect();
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
