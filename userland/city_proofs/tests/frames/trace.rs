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
//! Every pixel traces to a record. An empty city drawn at any moment is the
//! same frame, so time alone animates nothing. Each kind the city draws
//! changes the frame of a city that has seen it from one that has not. The
//! the records of log and kinds a reader does not know change nothing.

use city_proofs::draw;
use nonos_city::City;
use nonos_eventlog::*;

use super::samples::{context, drawn};

const T: u64 = 10_000;
/// Long enough after T for a building to have risen, soon enough that its
/// scaffold, a spark and a ship sailing in are all still showing.
const NOW: u64 = T + 1000;

fn city_after(events: &[Event<'_>]) -> City {
    let mut city = City::new();
    events.iter().for_each(|e| city.apply_event(T, e));
    city
}

#[test]
fn an_empty_city_is_the_same_frame_at_every_moment() {
    let empty = City::new();
    let first = draw(&empty, 0, 640, 360);
    for now in [1, 999, 60_000, u64::MAX / 2] {
        assert_eq!(draw(&empty, now, 640, 360), first, "at {now}");
    }
}

#[test]
fn every_kind_the_city_draws_changes_its_frame() {
    let base = draw(&city_after(&context()), NOW, 960, 540);
    for (name, event) in drawn() {
        let mut events = context();
        events.push(event);
        assert_ne!(draw(&city_after(&events), NOW, 960, 540), base, "{name} drew nothing");
    }
}

#[test]
fn the_logs_own_records_and_unknown_kinds_draw_nothing() {
    let base = draw(&city_after(&context()), NOW, 960, 540);
    let fork = Fork { parent: [1; 16], parent_seq: 2, parent_chain: [3; 32] };
    for event in
        [Event::Seal([0; 32]), Event::Fork(fork), Event::Unknown { kind: 0x0999, body: b"x" }]
    {
        let mut events = context();
        events.push(event);
        assert_eq!(draw(&city_after(&events), NOW, 960, 540), base, "{event:?}");
    }
}
