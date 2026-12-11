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
//! The landmarks: the crown burns of the hall amber while a sealed suite waits
//! and cyan once none does; the colour of the plant follows the load of the engine,
//! its cooling towers narrow to a waist and flare to a rim, and its
//! conduits pulse faster under load; with no load and nothing waiting,
//! nothing on them moves.

use city_neon::gbuf::Gbuf;
use city_neon::iso::View;
use city_neon::palette::*;
use city_neon::plant::{half, load_colour};
use city_neon::{hall, plant};
use nonos_city::City;
use nonos_eventlog::*;

fn hall_glow(c: &City) -> u32 {
    let (u, v) = hall::middle();
    let mut g = Gbuf::new(200, 400);
    hall::draw(&mut g, &View::centred(u, v, (100, 380), 0), c, 0);
    g.emit.iter().fold(0u32, |a, &e| a.max(e & 0x00FF_0000 | (e & 0xFF)))
}

#[test]
fn the_halls_crown_waits_amber_and_rests_cyan() {
    let mut c = City::new();
    let calm = hall_glow(&c);
    c.apply_event(1, &Event::TestSealed(TestSealed { digest: [7; 32], suite: "wire" }));
    let waiting = hall_glow(&c);
    assert_ne!(calm, waiting, "a waiting suite changes the crown");
    assert!((waiting >> 16) & 0xFF > waiting & 0xFF, "amber is redder than it is blue");
}

#[test]
fn the_plant_follows_the_load() {
    assert_eq!([load_colour(100), load_colour(700), load_colour(950)], [CYAN, AMBER, RED]);
    assert!(half(0) > half(80) && half(119) > half(80), "a waist below a flared rim");
    let pulses = |load: u16, now: u64| {
        let mut g = Gbuf::new(320, 240);
        let (u, v) = hall::middle();
        plant::draw(&mut g, &View::centred(u + 140, v, (160, 200), 1), load, now);
        g.emit.clone()
    };
    assert_ne!(pulses(300, 0), pulses(300, 400), "the conduits' pulses move");
}

#[test]
fn with_no_record_driving_them_the_landmarks_stand_still() {
    let (u, v) = hall::middle();
    let frame = |now: u64| {
        let mut g = Gbuf::new(320, 400);
        let view = View::centred(u + 70, v, (160, 300), 1);
        hall::draw(&mut g, &view, &City::new(), now);
        plant::draw(&mut g, &view, 0, now);
        (g.albedo, g.emit)
    };
    assert_eq!(frame(1_000), frame(7_300), "no load and nothing pending: nothing moves");
}
