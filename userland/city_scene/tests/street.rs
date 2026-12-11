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
//! The street laid out and who stands where: districts in order with a
//! lamp between, every door inside its tower, agents at their doors or in
//! the hall line, running from door to door at their pace, and the owner
//! kept on the street.

use city_scene::people::{agents, within_reach, Owner, QUICKEST_MS, REACH, RUN};
use city_scene::street::{lay, SQUARE};
use nonos_city::City;
use nonos_eventlog::*;

fn edit(c: &mut City, t: u64, agent: u16, path: &str) {
    c.apply_event(t, &Event::Edit(Edit { task: 1, agent, added: 9, removed: 0, size: 9, path }));
}

fn city() -> City {
    let mut c = City::new();
    edit(&mut c, 1, 0, "src/a.rs");
    edit(&mut c, 2, 1, "lib/b.rs");
    edit(&mut c, 3, 0, "src/c.rs");
    c
}

#[test]
fn districts_follow_the_square_in_order_with_a_lamp_between() {
    let c = city();
    let s = lay(&c, &[40, 60, 80], &[0, 1, 2]);
    assert_eq!(s.towers.len(), 3);
    assert_eq!(s.districts.len(), 2);
    assert!(s.districts[0] > SQUARE && s.districts[1] > s.districts[0]);
    assert_eq!(s.lamps.len(), 3);
    assert!(s.lamps[1] < s.districts[1] && s.lamps[1] > s.districts[0]);
    let src: Vec<usize> =
        s.towers.iter().filter(|p| p.x < s.districts[1]).map(|p| p.building).collect();
    assert_eq!(src, [0, 2], "a district's files side by side, in the order first written");
    for p in &s.towers {
        let w = [40, 60, 80][p.kind];
        assert!((p.x..p.x + w).contains(&s.doors[p.building]), "the door is in the tower");
    }
    assert!(s.len > s.towers.iter().map(|p| p.x).max().unwrap());
}

#[test]
fn agents_stand_at_their_doors_and_run_between_them() {
    let c = city();
    let s = lay(&c, &[40, 60, 80], &[0, 1, 2]);
    let still = agents(&c, &s, 100_000);
    assert_eq!(still[0].x, s.spot(c.agents[0].building, 0));
    assert!(still.iter().all(|f| !f.running));
    let from = s.spot(Some(0), 0);
    let to = s.spot(Some(2), 0);
    let took = ((to - from).abs() * 1000 / RUN).max(QUICKEST_MS) as u64;
    let mid = agents(&c, &s, 3 + took / 2)[0];
    assert!(mid.running && mid.x > from.min(to) && mid.x < from.max(to));
    assert_eq!(mid.west, to < from);
}

#[test]
fn a_halted_agent_does_not_run() {
    let mut c = city();
    c.agents[0].halted = true;
    let s = lay(&c, &[40, 60, 80], &[0, 1, 2]);
    assert!(!agents(&c, &s, 4)[0].running);
}

#[test]
fn the_owner_walks_and_turns_and_stays_on_the_street() {
    let s = lay(&city(), &[40, 60, 80], &[0, 1, 2]);
    let o = Owner::new().step(160, &s);
    assert_eq!((o.at(), o.west, o.moving), (Owner::new().at() + 10, false, true));
    let back = o.step(-16, &s);
    assert!(back.west && back.moving);
    let wall = Owner::new().step(-1_000_000, &s);
    assert_eq!(wall.at(), 8);
    assert!(!wall.step(-16, &s).moving, "at the west end a step goes nowhere");
    assert_eq!(Owner::new().step(1_000_000_000, &s).at(), s.len - 8);
}

#[test]
fn the_owner_reaches_the_nearest_agent_within_two_strides() {
    let c = city();
    let s = lay(&c, &[40, 60, 80], &[0, 1, 2]);
    let figs = agents(&c, &s, 100_000);
    let by = |x: i64| Owner { x: x * 16, ..Owner::new() };
    assert_eq!(within_reach(&figs, &by(figs[1].x + 3)), Some(1));
    assert_eq!(within_reach(&figs, &by(figs[1].x + REACH + 1)), None);
}
