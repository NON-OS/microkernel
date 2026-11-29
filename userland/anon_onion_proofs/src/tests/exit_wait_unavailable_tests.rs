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

//! A stream waiting for a circuit ends when Tor becomes unavailable.

use super::exit_circuit::LINES;
use super::exit_far::BEGIN;
use super::exit_net::net;

/*
 * A stream held for a circuit when Tor becomes unavailable ends at the next
 * turn, before any circuit it could have taken comes up, and no BEGIN is sent
 * for it afterwards. Here the network said this client is too old.
 */
#[test]
fn a_held_stream_ends_when_tor_becomes_unavailable_and_never_begins() {
    let mut n = net(&LINES);
    n.circuit(0);
    let id = n.open(18081, false).expect("held");
    n.state.began = n.now;
    n.state.outdated = true;
    n.tick(1);
    assert_eq!(n.stream(id), (0, "ended 8".into()), "REASON_NOROUTE, at once");
    n.state.outdated = false;
    let _ = n.bring_up();
    n.tick(1);
    assert!(n.look().iter().all(|s| s.1 != BEGIN || s.2 != id), "no BEGIN for it, ever");
}
