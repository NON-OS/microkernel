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

//! Isolation keys at their edges: one caller's tags apart and never joined to
//! another caller's, and a bound circuit never taken by another key however
//! long it waits (circuit/isolation.rs).

use crate::circuit::isolation::TAG_BYTES;
use crate::circuit::Isolation;

use super::exit_circuit::LINES;
use super::exit_net::net;

fn tagged(pid: u32, t: u8) -> Isolation {
    Isolation { pid, tag: [t; TAG_BYTES] }
}

#[test]
fn one_callers_tags_are_kept_apart_and_never_join_another_callers() {
    let mut n = net(&LINES);
    let (first, second) = (n.circuit(0), n.circuit(3));
    let a = n.open_with(443, false, tagged(1, 7)).expect("opened");
    let b = n.open_with(443, false, tagged(1, 8)).expect("opened");
    let c = n.open_with(443, false, tagged(2, 7)).expect("waits");
    let (on_a, on_b) = (n.stream(a).0, n.stream(b).0);
    assert!([first, second].contains(&on_a) && [first, second].contains(&on_b));
    assert_ne!(on_a, on_b, "two tags of one caller, two circuits");
    assert_eq!(n.stream(c).0, 0, "the same tag under another pid is another key");
    let d = n.open_with(443, false, tagged(1, 7)).expect("opened");
    assert_eq!(n.stream(d).0, on_a, "the same key shares");
}

#[test]
fn a_bound_circuit_is_never_taken_by_another_key_however_long_it_waits() {
    let mut n = net(&LINES);
    let only = n.circuit(0);
    n.open_for(443, false, 1).expect("opened");
    /* No new circuit is ever built: the link drops every CREATE2. */
    let b = n.open_for(443, false, 2).expect("waits");
    for _ in 0..40 {
        n.tick(1);
        n.state.circuits.retain(|c| c.id == only);
        assert_ne!(n.stream(b).0, only);
    }
    assert!(matches!(n.stream(b).1.as_str(), "opening") || n.stream(b).1.starts_with("ended"));
}
