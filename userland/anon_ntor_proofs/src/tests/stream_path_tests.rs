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

//! OP_CIRCUIT_PATH names a circuit relays only to a caller with a stream
//! on it, so the guard stays out of every other caller reach
//! (NKA-2026-126).

use crate::stream::{carries_own, Stream, FRONT};

fn opened_by(id: u16, circuit: u32, owner: u32) -> Stream {
    let mut s = Stream::new(id, circuit);
    s.owner = owner;
    s
}

#[test]
fn a_caller_is_told_the_path_of_a_circuit_it_has_a_stream_on_and_no_other() {
    let streams = vec![opened_by(1, 9, 40), opened_by(2, 9, 41), opened_by(3, 8, FRONT)];
    for (owner, circuit, want) in [
        (40, 9, true),
        (41, 9, true),
        (40, 8, false),
        (41, 8, false),
        (42, 9, false),
        (40, 7, false),
    ] {
        assert_eq!(carries_own(&streams, owner, circuit), want, "{owner} {circuit}");
    }
    assert!(!carries_own(&[], 40, 9), "an idle circuit is no caller's");
}

#[test]
fn the_handler_asks_before_it_writes_a_relay() {
    let src = include_str!("../../../capsule_net_anon/src/server/handlers/path.rs");
    let at = |s: &str| src.find(s).unwrap_or(usize::MAX);
    assert!(at("!carries_own(&state.streams, sender, id)") < at("relay.address"));
    let dispatch = include_str!("../../../capsule_net_anon/src/server/dispatch.rs");
    assert!(dispatch.contains("OP_CIRCUIT_PATH => circuit_path(state, sender, body, tx)"));
}
