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
//! The memory of a held model: a heap with no room for it refuses the
//! open, and the gate of a development image keeps none of it once the
//! engine serves.

use crate::weights::room_for;
use tide_abi::errno;

const SERVER: &str = include_str!("../../capsule_tide/src/server.rs");
const RUNNER: &str = include_str!("../../capsule_tide/src/host/runner.rs");

#[test]
fn a_model_that_fits_is_given_its_bytes() {
    assert_eq!(room_for(4096), Ok(vec![0u8; 4096]));
    assert_eq!(room_for(0), Ok(Vec::new()));
}

#[test]
fn a_model_the_heap_has_no_room_for_is_refused() {
    assert_eq!(room_for(1 << 62), Err(errno::ENOMEM), "no such block");
    assert_eq!(room_for(u64::MAX), Err(errno::ENOMEM), "past the address space");
    assert!(RUNNER.contains("super::weights::room_for(span)?"), "the runner asks for it");
}

#[test]
fn the_gate_keeps_no_model_once_the_engine_serves() {
    let gate = SERVER.find("crate::gate::run(&mut TideHost::new(").expect("a host of its own");
    let host = SERVER.find("let mut host = TideHost::new(").expect("the host that serves");
    assert!(gate < host, "the gate is over, its models given back, before the engine serves");
}
