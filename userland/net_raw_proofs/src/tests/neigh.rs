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

//! The neighbour table.

use super::arp::HOST;
use crate::neigh::{Neighbours, TTL_MS};

#[test]
fn a_host_is_remembered_for_its_while_and_the_table_never_overflows() {
    let mut n = Neighbours::default();
    n.learn([10, 9, 0, 9], HOST, 0);
    assert_eq!(n.lookup([10, 9, 0, 9], TTL_MS - 1), Some(HOST));
    assert_eq!(n.lookup([10, 9, 0, 9], TTL_MS), None, "stale");
    for i in 0..200u8 {
        n.learn([10, 9, 1, i], [i; 6], 1_000 + u64::from(i));
    }
    assert_eq!(n.lookup([10, 9, 1, 199], 2_000), Some([199; 6]), "the newest is kept");
    assert_eq!(n.lookup([10, 9, 1, 0], 2_000), None, "the oldest made room");
}
