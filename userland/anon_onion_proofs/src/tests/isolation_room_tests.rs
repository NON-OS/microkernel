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

//! Room for another app is made by tearing an idle bound circuit down, never
//! by unbinding it (out/room.rs, circuit/isolation.rs): the circuit leaves
//! the table with a DESTROY, every circuit left keeps its key, and the new
//! app rides a circuit built for it.

use std::vec::Vec;

use crate::cell::Cell;
use crate::circuit::Isolation;

use super::exit_circuit::LINES;
use super::exit_net::net;

#[test]
fn a_full_table_of_one_apps_idle_circuits_gives_one_up_and_rebinds_none() {
    let mut n = net(&LINES);
    let a = Isolation::of_pid(1);
    let held = n.fill();
    for c in n.state.circuits.iter_mut() {
        c.isolation = Some(a);
    }
    let b = n.open_for(443, false, 2).expect("waits for a circuit of its own");
    assert_eq!(n.stream(b).0, 0, "no circuit of app 1 is taken");
    n.tick(1);
    let gone: Vec<u32> =
        held.iter().copied().filter(|h| !n.state.circuits.iter().any(|c| c.id == *h)).collect();
    assert_eq!(gone.len(), 1, "one idle circuit is given up");
    let sent = &n.state.link.as_ref().unwrap().sent;
    assert!(
        sent.iter().filter_map(|x| Cell::decode(x)).any(|c| c.command == 4 && c.circuit == gone[0]),
        "with a DESTROY"
    );
    for c in n.state.circuits.iter().filter(|c| held.contains(&c.id)) {
        assert_eq!(c.isolation, Some(a), "every circuit left keeps app 1's key");
    }
    let drawn = n.bring_up();
    n.tick(1);
    assert!(!held.contains(&drawn), "app 2 rides a circuit built for it");
    assert_eq!(n.stream(b).0, drawn);
    assert_eq!(
        n.state.circuits.iter().find(|c| c.id == drawn).unwrap().isolation,
        Some(Isolation::of_pid(2))
    );
}
