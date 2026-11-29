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

//! Streams of different apps never share a circuit (circuit/isolation.rs):
//! a circuit takes its first stream's key, a stream of another key waits for
//! a circuit of its own, and streams of one key share as before.

use std::vec::Vec;

use crate::circuit::Isolation;

use super::exit_circuit::LINES;
use super::exit_net::net;

#[test]
fn a_second_app_waits_for_its_own_circuit_rather_than_ride_the_first_apps() {
    let mut n = net(&LINES);
    let only = n.circuit(0);
    let a = n.open_for(443, false, 1).expect("opened");
    assert_eq!(n.stream(a).0, only, "the first app takes the one circuit open");
    assert_eq!(n.state.circuits[0].isolation, Some(Isolation::of_pid(1)), "and binds it");
    let b = n.open_for(443, false, 2).expect("it waits rather than ride app 1's circuit");
    assert_eq!(n.stream(b).0, 0);
    n.tick(1);
    let drawn = n.bring_up();
    n.tick(1);
    assert_eq!(n.stream(b).0, drawn, "its own circuit");
    assert_ne!(drawn, only);
    assert_eq!(
        n.state.circuits.iter().find(|c| c.id == drawn).unwrap().isolation,
        Some(Isolation::of_pid(2))
    );
}

#[test]
fn one_apps_streams_share_its_circuit() {
    let mut n = net(&LINES);
    let only = n.circuit(0);
    let ids: Vec<u16> = (0..3).map(|_| n.open_for(443, false, 1).expect("opened")).collect();
    let on: Vec<u32> = ids.iter().map(|s| n.stream(*s).0).collect();
    assert_eq!(on, [only, only, only]);
}

#[test]
fn another_installers_streams_never_ride_its_circuits() {
    /* Two installers are two apps; an exit carrying both would link them. */
    let mut n = net(&LINES);
    let warm = n.circuit(0);
    n.state.circuits[0].warm = true;
    for exit in [3, 4, 6] {
        n.circuit(exit);
    }
    let mut on = |caller: u32| {
        let id = n.open_for(443, true, caller).expect("opened");
        n.stream(id).0
    };
    let a: Vec<u32> = (0..2).map(|_| on(41)).collect();
    let b: Vec<u32> = (0..2).map(|_| on(42)).collect();
    assert_eq!(a[0], warm, "the first installer takes the warm one");
    assert!(b.iter().all(|c| !a.contains(c)), "no circuit carries both: {a:?} {b:?}");
}
