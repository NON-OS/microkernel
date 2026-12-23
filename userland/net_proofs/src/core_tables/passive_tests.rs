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

//! Passive opens in net.core's connection table: a connection a listener
//! took is marked so to its own client alone, and handle 0 is never a
//! connection.

use super::handles::Handles;

type Conns = Handles<u32, 32>;

const A: u32 = 70;
const B: u32 = 71;

fn passive(t: &Conns) -> Vec<bool> {
    t.each().map(|(_, _, p)| p).collect()
}

#[test]
fn a_passive_open_is_marked_to_its_own_client_alone() {
    let mut t = Conns::new();
    let active = t.alloc(A, 1).unwrap();
    let taken = t.alloc_passive(A, 2).unwrap();
    assert!(t.is_passive(taken, A) && !t.is_passive(active, A));
    assert!(!t.is_passive(taken, B), "another client learns nothing of it");
    assert_eq!(passive(&t), vec![false, true]);
    assert_eq!(t.get(0, A), None, "0 is no connection");
}
