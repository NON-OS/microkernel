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

//! A general circuit that fails to build: with a hop up it ends alone, and
//! the streams beside it go on; with none up the link is opened anew.

use std::boxed::Box;

use crate::cell::{Cell, Frame, CELL_DESTROY};
use crate::circuit::{CircuitStage, Hop, HOP_MS};
use crate::manager::pump_tick;

use super::exit_circuit::LINES;
use super::exit_far::{CONNECTED, DATA};
use super::exit_net::{net, Net};

/// A stream open on one circuit, and a second circuit being built beside it
/// with `hops` of its hops up: the stream, its circuit, the one in building.
fn beside(hops: usize) -> (Net, u16, u32, u32) {
    let mut n = net(&LINES);
    let good = n.circuit(1);
    let id = n.open(443, false).unwrap();
    n.look();
    n.answer(good, CONNECTED, id, &[]);
    assert_eq!(n.stream(id), (good, "open".into()));
    n.tick(1);
    let building = n.state.circuits.last_mut().expect("one drawn");
    assert!(building.stage == CircuitStage::Handshaking);
    building.hops = (0..hops).map(|i| Hop::new(&[i as u8 + 1; 72])).collect();
    let id_building = building.id;
    n.look();
    (n, id, good, id_building)
}

/// What a far relay that refuses the next hop sends back down the circuit.
fn destroyed(n: &mut Net, circuit: u32) {
    let cell = Cell::new(circuit, CELL_DESTROY);
    n.state.link.as_mut().unwrap().inbound.push_back(Frame::Fixed(Box::new(cell)));
    pump_tick(&mut n.state, n.now);
}

fn goes_on(mut n: Net, id: u16, good: u32, failed: u32) {
    let link = n.state.link.as_ref().expect("the link stays");
    let told = link.sent.iter().map(|b| Cell::decode(b).unwrap());
    assert!(told.into_iter().any(|c| (c.circuit, c.command) == (failed, CELL_DESTROY)));
    let dead = n.state.circuits.iter().find(|c| c.id == failed).expect("not retired yet");
    assert!(dead.stage == CircuitStage::Dead);
    n.answer(good, DATA, id, b"still here");
    let stream = n.state.streams.iter().find(|s| s.id == id).unwrap();
    assert_eq!(stream.inbound, b"still here");
    assert_eq!(n.stream(id), (good, "open".into()));
}

#[test]
fn a_far_relay_that_refuses_ends_its_circuit_and_no_stream_beside_it() {
    for hops in [1, 2] {
        let (mut n, id, good, building) = beside(hops);
        destroyed(&mut n, building);
        goes_on(n, id, good, building);
    }
}

#[test]
fn a_far_relay_that_says_nothing_ends_its_circuit_and_no_stream_beside_it() {
    for hops in [1, 2] {
        let (mut n, id, good, building) = beside(hops);
        n.tick(HOP_MS as u64 / 1000);
        goes_on(n, id, good, building);
    }
}

#[test]
fn a_guard_that_says_nothing_or_refuses_has_its_link_opened_anew() {
    let (mut n, ..) = beside(0);
    n.tick(HOP_MS as u64 / 1000);
    assert!(n.state.link.is_none() && n.state.circuits.is_empty() && n.state.streams.is_empty());
    let (mut n, _, _, building) = beside(0);
    destroyed(&mut n, building);
    assert!(n.state.link.is_none() && n.state.circuits.is_empty() && n.state.streams.is_empty());
}

#[test]
fn a_new_circuit_is_drawn_in_the_place_of_the_one_that_failed() {
    let (mut n, _, _, building) = beside(1);
    destroyed(&mut n, building);
    crate::manager::retire_tick(&mut n.state, n.now);
    assert!(n.state.circuits.iter().all(|c| c.id != building));
    n.tick(1);
    let next = n.state.circuits.last().unwrap();
    assert!(next.stage == CircuitStage::Handshaking && next.id != building);
}
