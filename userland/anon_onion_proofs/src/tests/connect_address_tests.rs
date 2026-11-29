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

//! The forms of a .onion address a stream may name, and one that is refused.

use std::vec::Vec;

use super::world::{net, Faults};

#[test]
fn the_rooted_and_upper_case_forms_reach_the_same_service() {
    let mut n = net(Faults::default(), |_| {});
    let host = std::format!("{}.", n.address().to_ascii_uppercase());
    let id = n.open(host.as_bytes(), 80).unwrap();
    n.run(40);
    assert_eq!(n.stream(id).0, "open");
}

#[test]
fn an_address_that_is_not_valid_is_refused_at_open() {
    let mut n = net(Faults::default(), |_| {});
    let mut host: Vec<u8> = n.address().into_bytes();
    host[3] = if host[3] == b'a' { b'b' } else { b'a' };
    assert_eq!(n.open(&host, 80), Err("bad onion"));
    assert!(n.state.streams.is_empty() && n.state.onion.is_empty());
    assert!(n.state.link.as_ref().unwrap().sent.is_empty(), "nothing went out for it");
}
