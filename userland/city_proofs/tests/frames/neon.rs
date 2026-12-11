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
//! The neon city (city_neon) over the fixture, with the trace proofs'
//! records laid on it so tests, builds and refusals all show: its busiest
//! district at 1280x720, two screen pixels to a city pixel.

use city_neon::iso::TILE;
use city_neon::Neon;
use city_proofs::{replay, TERMINAL16};
use nonos_city::world::layout::block_origin;
use nonos_city::City;

use super::png;
use super::samples::{context, drawn};

pub fn neon_city() -> City {
    let mut city = replay(TERMINAL16);
    let t = city.t_ms;
    for e in context().into_iter().chain(drawn().into_iter().map(|(_, e)| e)) {
        city.apply_event(t, &e);
    }
    city
}

/// The middle of the district with the most buildings, in units.
pub fn busiest(city: &City) -> (i64, i64) {
    let d = (0..city.districts.len()).max_by_key(|&d| city.districts[d].buildings).expect("districts");
    let (bx, by) = block_origin(city.districts[d].block);
    (bx as i64 * TILE + TILE * 7 / 2, by as i64 * TILE + TILE * 7 / 2)
}

pub fn shot(city: &City, now: u64, centre: (i64, i64), (w, h): (usize, usize), k: usize) -> Vec<u32> {
    let mut n = Neon::new();
    n.render(city, now, centre, w / k, h / k);
    let mut px = vec![0xFF00_0000u32; w * h];
    n.present(&mut px, w, (w, h), (0, 0), k);
    px
}

#[test]
fn the_busiest_district_at_night_in_the_rain() {
    let city = neon_city();
    let px = shot(&city, city.t_ms + 60_000, busiest(&city), (1280, 720), 3);
    png::save("neon_district_1280x720", &px, 1280);
}
