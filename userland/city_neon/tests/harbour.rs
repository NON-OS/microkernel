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
//! The harbour: its water has lit crests, a signed build ship
//! carries cargo glowing cyan, a failed one a red light at its mast, and a
//! ship sails out of the harbour once its minute at the berth is done.

use city_neon::gbuf::Gbuf;
use city_neon::harbour::{self, water, DOCKED_MS};
use city_neon::iso::{View, TILE};
use city_neon::palette::*;
use nonos_city::world::layout::{block_origin, HARBOUR_BLOCK};
use nonos_city::world::Ship;

fn ship(ok: bool, sealed: bool) -> Ship {
    Ship { t_ms: 0, ok, sealed, target: "x86_64".into() }
}

fn harbour_at(ships: &[Ship], now: u64) -> Gbuf {
    let (bx, by) = block_origin(HARBOUR_BLOCK);
    let (u, v) = (bx as i64 * TILE + 60, by as i64 * TILE + 60);
    let mut g = Gbuf::new(320, 240);
    harbour::draw(&mut g, &View::centred(u, v, (160, 120), 0), ships, now);
    g
}

fn has(g: &Gbuf, c: u32) -> bool {
    g.albedo.contains(&c)
}

#[test]
fn the_water_has_crests_and_stays_still() {
    let patch = || (0..64 * 24).map(|i| water(i % 64, i / 64)).collect::<Vec<_>>();
    assert!(patch().iter().any(|t| t.emit != 0), "a crest catches the light");
    assert_eq!(patch(), patch(), "and the same water is drawn every time");
}

#[test]
fn a_ships_cargo_and_mast_tell_its_build() {
    assert!(has(&harbour_at(&[ship(true, true)], 0), CYAN), "a signed build glows cyan");
    assert!(!has(&harbour_at(&[ship(true, false)], 0), CYAN), "an unsigned one does not");
    assert!(has(&harbour_at(&[ship(false, false)], 0), RED), "a failed build shows red");
    assert!(!has(&harbour_at(&[ship(true, false)], 0), RED), "a good one does not");
}

#[test]
fn a_ship_sails_out_after_its_minute() {
    let piers = harbour_at(&[], 0).albedo;
    let docked = harbour_at(&[ship(false, true)], DOCKED_MS).albedo;
    let sailing = harbour_at(&[ship(false, true)], DOCKED_MS + 4000).albedo;
    let gone = harbour_at(&[ship(false, true)], DOCKED_MS + 600_000).albedo;
    assert_ne!(docked, piers, "a ship at its berth");
    assert_ne!(sailing, docked, "it moves once its minute is up");
    assert_eq!(gone, piers, "and leaves the harbour");
}
