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

//! The link to the guard goes under a lookup, or says nothing: the lookup
//! starts over on the next one, and blames no relay it never reached.

use super::world::{net, Faults, Net};
use crate::manager::{circuit_tick, link_tick, onion_tick, pump_tick};

/// One turn of the ticks in the order the capsule runs them.
fn turn(n: &mut Net) {
    link_tick(&mut n.state, n.now);
    circuit_tick(&mut n.state, n.now);
    onion_tick(&mut n.state, n.now);
    pump_tick(&mut n.state, n.now);
}

fn close(n: &mut Net) {
    n.state.link.as_mut().expect("a link").closed = true;
}

/// On the next link the lookup reaches the service.
fn connects(mut n: Net, id: u16) {
    for _ in 0..8 {
        n.pass(1);
        link_tick(&mut n.state, n.now);
    }
    assert!(n.state.link.is_some(), "the link is opened anew");
    n.run(40);
    assert_eq!(n.stream(id).0, "open");
}

#[test]
fn a_guard_that_says_nothing_costs_the_lookup_its_link_and_no_hsdir() {
    let mut n = net(Faults::default(), |_| {});
    let id = n.open(n.address().as_bytes(), 80).unwrap();
    onion_tick(&mut n.state, n.now);
    assert_eq!(n.state.circuits.len(), 1, "to the first HSDir");
    n.pass(9);
    turn(&mut n);
    assert!(n.state.link.is_some(), "the guard has its time");
    n.pass(1);
    turn(&mut n);
    assert!(n.state.link.is_none() && n.state.circuits.is_empty());
    assert_eq!(n.stream(id).0, "opening");
    assert!(!n.log().iter().any(|l| l.contains("hsdir did not answer")), "{:#?}", n.log());
    connects(n, id);
}

#[test]
fn a_link_that_takes_no_write_has_no_hsdir_passed_over() {
    let mut n = net(Faults::default(), |_| {});
    let id = n.open(n.address().as_bytes(), 80).unwrap();
    close(&mut n);
    onion_tick(&mut n.state, n.now);
    assert_eq!(n.state.onion[0].hsdirs.len(), 6, "none was asked, so all are left");
    assert_eq!(n.stream(id).0, "opening");
    turn(&mut n);
    assert!(n.state.link.is_none());
    connects(n, id);
}

#[test]
fn a_lookup_at_any_stage_starts_over_on_the_next_link() {
    for rounds in 1..12 {
        let mut n = net(Faults::default(), |_| {});
        n.world.meets = false;
        let id = n.open(n.address().as_bytes(), 80).unwrap();
        n.run(rounds);
        // Its last introduction point was the one in flight.
        n.state.onion[0].intro_points.clear();
        close(&mut n);
        pump_tick(&mut n.state, n.now);
        assert!(n.state.link.is_none(), "round {rounds}");
        assert_eq!(n.stream(id).0, "opening", "round {rounds}");
        n.world.meets = true;
        connects(n, id);
    }
}

#[test]
fn a_stream_its_service_carries_ends_with_the_link() {
    let mut n = net(Faults::default(), |_| {});
    let id = n.open(n.address().as_bytes(), 80).unwrap();
    n.run(40);
    assert_eq!(n.stream(id).0, "open");
    let answered = n.open(n.address().as_bytes(), 443).unwrap();
    n.exchange();
    assert_eq!(n.stream(answered).0, "open", "the kept circuit carried it");
    let waiting = n.open(n.address().as_bytes(), 81).unwrap();
    close(&mut n);
    pump_tick(&mut n.state, n.now);
    assert_eq!(n.stream(id).0, "gone");
    assert_eq!(n.stream(answered).0, "gone", "the service carried it");
    assert_eq!(n.stream(waiting).0, "opening", "its BEGIN reached nothing it heard from");
    onion_tick(&mut n.state, n.now);
    assert_eq!(n.state.onion.len(), 1, "looked up as any stream the link left");
    assert_eq!(n.state.onion[0].stream, waiting);
    connects(n, waiting);
}

#[test]
fn a_lookup_with_no_link_ends_in_the_time_it_was_given() {
    let mut n = net(Faults::default(), |_| {});
    let id = n.open(n.address().as_bytes(), 80).unwrap();
    close(&mut n);
    pump_tick(&mut n.state, n.now);
    n.pass(46);
    onion_tick(&mut n.state, n.now);
    assert!(n.stream(id).0.starts_with("ended"), "{}", n.stream(id).0);
    assert!(n.state.onion.is_empty());
}
