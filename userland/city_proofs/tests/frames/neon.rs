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
//! district close up, halfway back, and the whole city from far back.

use city_neon::iso::TILE;
use city_neon::Neon;
use city_proofs::{replay, TERMINAL16};
use nonos_city::world::layout::block_origin;
use nonos_city::City;

use super::png;
use super::samples::{context, drawn};

pub fn neon_city() -> City {
    let mut city = replay(TERMINAL16).expect("the recorded log reads");
    let t = city.t_ms;
    for e in context().into_iter().chain(drawn().into_iter().map(|(_, e)| e)) {
        city.apply_event(t, &e);
    }
    city
}

/// The middle of the district with the most buildings, in units.
pub fn busiest(city: &City) -> (i64, i64) {
    let d =
        (0..city.districts.len()).max_by_key(|&d| city.districts[d].buildings).expect("districts");
    let (bx, by) = block_origin(city.districts[d].block);
    (bx as i64 * TILE + TILE * 7 / 2, by as i64 * TILE + TILE * 7 / 2)
}

pub fn shot(
    city: &City,
    now: u64,
    centre: (i64, i64),
    out: u32,
    (w, h): (usize, usize),
    k: usize,
) -> Vec<u32> {
    let mut n = Neon::new();
    n.render(city, now, centre, out, w / k, h / k);
    let mut px = vec![0xFF00_0000u32; w * h];
    n.present(&mut px, w, (w, h), (0, 0), k);
    px
}

#[test]
fn the_busiest_district_at_night() {
    let city = neon_city();
    let px = shot(&city, city.t_ms + 60_000, busiest(&city), 0, (1280, 720), 3);
    png::save("neon_district_1280x720", &px, 1280);
}

#[test]
fn the_whole_city_from_far_back_and_halfway_in() {
    let city = neon_city();
    let mid = city_neon::iso::TILE * 4;
    for (out, name) in [(2, "neon_city_whole"), (1, "neon_city_half")] {
        let at = if out == 2 { (mid, mid) } else { busiest(&city) };
        let px = shot(&city, city.t_ms + 60_000, at, out, (1280, 720), 2);
        png::save(&format!("{name}_1280x720"), &px, 1280);
    }
}

#[test]
fn agents_at_their_doors_close_up() {
    let city = neon_city();
    let now = city.t_ms + 60_000;
    let a = &city.agents[3];
    let at = city_neon::crowd::door(&city, a.building, a.id, now);
    let px = shot(&city, now, at, 0, (1280, 720), 4);
    png::save("neon_agents_1280x720", &px, 1280);
}

#[test]
fn an_agent_walking_the_street() {
    let city = neon_city();
    let i = (0..city.agents.len()).max_by_key(|&i| city.agents[i].moved_ms).expect("agents");
    let now = city.agents[i].moved_ms + 1500;
    let p = city_neon::crowd::crowd(&city, now)[i];
    assert_eq!(p.doing, city_neon::crowd::Doing::Walking);
    let px = shot(&city, now, p.at, 0, (1280, 720), 4);
    png::save("neon_walking_1280x720", &px, 1280);
}

#[test]
fn the_town_hall_and_the_power_plant() {
    let city = neon_city();
    let now = city.t_ms + 60_000;
    let px = shot(&city, now, city_neon::hall::middle(), 1, (1280, 720), 2);
    png::save("neon_landmarks_1280x720", &px, 1280);
}

#[test]
fn the_harbour_with_its_ships() {
    let city = neon_city();
    assert!(!city.ships.is_empty(), "the trace has builds to ship");
    let last = city.ships.iter().map(|s| s.t_ms).max().unwrap_or(0);
    let (bx, by) = block_origin(nonos_city::world::layout::HARBOUR_BLOCK);
    let at = (bx as i64 * TILE + TILE * 3, by as i64 * TILE + TILE * 7 / 2);
    let px = shot(&city, last + 20_000, at, 0, (1280, 720), 2);
    png::save("neon_harbour_1280x720", &px, 1280);
}
