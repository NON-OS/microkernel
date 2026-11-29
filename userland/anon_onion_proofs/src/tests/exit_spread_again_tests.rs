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

//! A stream of an install refused before it connected goes to a circuit its
//! installer's other streams are not on (spread_rule.rs).

use std::vec::Vec;

use super::exit_circuit::LINES;
use super::exit_far::END;
use super::exit_net::net;

#[test]
fn a_stream_refused_before_it_connected_goes_where_its_others_are_not() {
    let mut n = net(&LINES);
    let ids: Vec<u32> = [0, 3, 4, 6, 7].into_iter().map(|exit| n.circuit(exit)).collect();
    n.state.circuits[0].warm = true;
    let streams: Vec<u16> = (0..3).map(|_| n.open_for(443, true, 41).expect("opened")).collect();
    let before: Vec<u32> = streams.iter().map(|s| n.stream(*s).0).collect();
    let broken = streams[1];
    n.answer(before[1], END, broken, &[4]);
    let after = n.stream(broken).0;
    assert!(after != 0, "sent to another exit at once");
    assert!(
        !before.contains(&after) || after == before[1],
        "not onto a sibling's circuit: {before:?} -> {after}"
    );
    assert!(ids.contains(&after));
}
