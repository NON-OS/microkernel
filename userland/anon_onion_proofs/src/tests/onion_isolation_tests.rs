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

//! A kept rendezvous circuit to an onion service carries only the key of the
//! stream it was built for (circuit/isolation.rs).

use crate::circuit::Isolation;

use super::world::{net, Faults};

#[test]
fn a_kept_rendezvous_circuit_carries_only_its_own_key() {
    let mut n = net(Faults::default(), |_| {});
    let addr = n.address();
    let first = n.open_as(addr.as_bytes(), 80, Isolation::of_pid(1)).unwrap();
    n.run(40);
    assert_eq!(n.stream(first).0, "open");
    let introduced = n.world.introduced_at.len();
    let again = n.open_as(addr.as_bytes(), 80, Isolation::of_pid(1)).unwrap();
    n.run(40);
    assert_eq!(n.stream(again).0, "open");
    assert_eq!(n.world.introduced_at.len(), introduced, "the same key rides the kept circuit");
    let other = n.open_as(addr.as_bytes(), 80, Isolation::of_pid(2)).unwrap();
    n.run(40);
    assert_eq!(n.stream(other).0, "open");
    assert!(
        n.world.introduced_at.len() > introduced,
        "another key is introduced afresh, on its own circuit"
    );
}
