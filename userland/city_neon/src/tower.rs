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
//! A whole building on its plot: its tiers stacked and stepping in, risen
//! as far as the clock says with a magenta scaffold on the floors still
//! going up, each tier walls from the facade and its top a roof, and
//! its gear on the highest.

use super::building::{landmark, spec, Spec, FLOOR, MOST};
use super::chunks::{key, Chunks, Key};
use super::crown::{beacon, billboard, spire, Crown};
use super::facade::{wall, Spot};
use super::gbuf::{Gbuf, Texel};
use super::iso::View;
use super::palette::*;
use super::prism::{block, Block, Face};
use super::render::plot;
use super::roof::{gear, roof};
use super::style::STYLES;
use super::tower_kept::{keeps, Kept};
use alloc::collections::BTreeSet;
use alloc::vec::Vec;
use nonos_city::City;

/// Draws `s` with the middle of its footprint at (cu, cv).
pub fn tower(g: &mut Gbuf, view: &View, s: &Spec, (cu, cv): (i64, i64), deco: u64) {
    let st = &STYLES[s.style % STYLES.len()];
    let (mut floor, mut top) = (0i64, None);
    for &(n, inset) in s.tiers.iter().filter(|t| t.0 > 0) {
        let n = n.min(s.state.risen - floor);
        if n <= 0 {
            break;
        }
        let h = s.half - inset;
        let b = Block {
            u0: cu - h,
            v0: cv - h,
            u1: cu + h,
            v1: cv + h,
            z0: floor * FLOOR,
            z1: (floor + n) * FLOOR,
        };
        let (w, tz) = (2 * h, b.z1);
        let rising = s.state.risen < s.floors;
        block(g, view, b, &mut |f, a, up| {
            let up = up + b.z0;
            match f {
                Face::Top => roof(s, st.roof, (a, up - b.z0), w),
                _ if rising && up >= tz - 2 * FLOOR && (a % 3 == 0 || up % 3 == 0) => {
                    Texel { albedo: MAGENTA, emit: ramp(MAGENTA).glow }
                }
                _ => wall(
                    s,
                    st,
                    Spot {
                        across: a,
                        width: w,
                        up,
                        top: tz,
                        front: f == Face::Left && inset == 0,
                        out: view.out,
                    },
                ),
            }
        });
        floor += n;
        top = Some((b.u0, b.v0, b.z1, w));
    }
    if let Some((u, v, z, w)) = top.filter(|_| s.state.risen < s.floors) {
        super::drones::builders(g, view, (u, v, z), w, deco);
    }
    if let Some((u, v, z, w)) = top.filter(|_| s.state.risen >= s.floors) {
        match s.crown {
            Crown::Spire => spire(g, view, (u, v, z), w, beacon(s)),
            Crown::Billboard if w >= 10 => {
                let accent = if s.seed.is_multiple_of(2) { AMBER } else { CYAN };
                billboard(g, view, (u, v, z), w, &s.sign.0[..s.sign.1 as usize], accent);
            }
            _ => gear(g, view, s, (u, v, z), w),
        }
    }
}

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
