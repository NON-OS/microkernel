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

//! A kept rendezvous circuit that takes a BEGIN and says nothing: the stream
//! is looked up afresh under its id, inside the time its open was given, and
//! the circuit takes no more streams.

use super::world::{net, Faults, Net};
use crate::manager::{onion_tick, send_data};

const REQUEST: &[u8] = b"GET /v1/status HTTP/1.0\r\nHost: lander\r\n\r\n";

/// A stream open to the service, and the rendezvous circuit it left kept.
fn kept() -> (Net, u32) {
    let mut n = net(Faults::default(), |_| {});
    let first = n.open(n.address().as_bytes(), 80).unwrap();
    n.run(40);
    assert_eq!(n.stream(first).0, "open");
    let kept = n.state.circuits.iter().find(|c| c.service.is_some()).map(|c| c.id).unwrap();
    (n, kept)
}

fn circuit_of(n: &Net, id: u16) -> u32 {
    n.state.streams.iter().find(|s| s.id == id).map(|s| s.circuit).unwrap()
}

#[test]
fn a_silent_kept_circuit_sends_its_stream_to_a_lookup() {
    let (mut n, kept) = kept();
    n.world.deaf.push(kept);
    let id = n.open(n.address().as_bytes(), 443).unwrap();
    assert_eq!(circuit_of(&n, id), kept, "the kept circuit takes it");
    assert!(n.state.onion.is_empty(), "no lookup while an answer may come");
    n.exchange();
    assert_eq!(n.stream(id).0, "opening");
    assert!(send_data(&mut n.state, id, REQUEST).is_err(), "its bytes wait with the caller");
    assert!(n.world.service_requests.is_empty());

    n.pass(9);
    onion_tick(&mut n.state, n.now);
    assert!(n.state.onion.is_empty(), "still inside its wait");
    n.pass(1);
    onion_tick(&mut n.state, n.now);
    assert_eq!(n.state.onion.len(), 1, "looked up at the end of its wait");
    assert_eq!(n.state.onion[0].stream, id, "under the same id");
    assert_eq!(circuit_of(&n, id), 0, "off the silent circuit");
    assert!(send_data(&mut n.state, id, REQUEST).is_err(), "nothing goes down it");

    n.run(40);
    assert_eq!(n.stream(id).0, "open");
    assert_ne!(circuit_of(&n, id), kept);
    assert_eq!(n.state.streams.iter().find(|s| s.id == id).unwrap().owner, 7, "one owner");
    assert!(send_data(&mut n.state, id, REQUEST).is_ok());
    n.exchange();
    assert_eq!(n.world.service_requests, [REQUEST.to_vec()], "sent once, on the new circuit");

    let next = n.open(n.address().as_bytes(), 80).unwrap();
    assert!(n.state.onion.is_empty(), "the new circuit is kept in turn");
    assert_ne!(circuit_of(&n, next), kept, "the silent circuit takes no more streams");
}

#[test]
fn the_lookup_after_a_silent_circuit_keeps_the_time_the_open_was_given() {
    let (mut n, kept) = kept();
    n.world.deaf.push(kept);
    let opened = n.now;
    let id = n.open(n.address().as_bytes(), 443).unwrap();
    n.pass(10);
    onion_tick(&mut n.state, n.now);
    assert_eq!(n.state.onion[0].deadline, opened + 45);
    n.world.meets = false;
    n.run(40);
    n.pass(25);
    onion_tick(&mut n.state, n.now);
    assert_eq!(n.stream(id).0, "opening", "inside its time");
    n.pass(10);
    onion_tick(&mut n.state, n.now);
    assert_eq!(n.stream(id).0, "ended 7", "at its time, not ten seconds past it");
}

#[test]
fn a_kept_circuit_that_answers_keeps_its_stream() {
    let (mut n, kept) = kept();
    let id = n.open(n.address().as_bytes(), 443).unwrap();
    n.exchange();
    assert_eq!(n.stream(id).0, "open");
    onion_tick(&mut n.state, n.now);
    assert!(n.state.begun.is_empty(), "answered, it waits no more");
    n.pass(11);
    onion_tick(&mut n.state, n.now);
    assert!(n.state.onion.is_empty(), "no lookup for a stream the service carries");
    assert_eq!(circuit_of(&n, id), kept);
    assert!(send_data(&mut n.state, id, REQUEST).is_ok());
    let next = n.open(n.address().as_bytes(), 80).unwrap();
    assert_eq!(circuit_of(&n, next), kept, "and it takes the next stream");
}

#[test]
fn a_silent_circuit_ends_no_stream_it_carries() {
    let (mut n, kept) = kept();
    let first = n.state.streams[0].id;
    n.world.deaf.push(kept);
    let _ = n.open(n.address().as_bytes(), 443).unwrap();
    n.pass(10);
    onion_tick(&mut n.state, n.now);
    crate::manager::retire_tick(&mut n.state, n.now);
    assert_eq!(n.stream(first).0, "open");
    assert!(n.state.circuits.iter().any(|c| c.id == kept), "kept while it carries a stream");
}
