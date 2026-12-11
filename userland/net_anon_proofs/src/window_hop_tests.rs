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

//! A DATA cell is taken only from the hop its streams run to: a guard or
//! middle relay writing into a stream closes the circuit (NKA-2026-124).

use crate::window_rule::from_stream_hop;

#[test]
fn only_the_last_hop_may_send_data() {
    for hops in 0..=8usize {
        for hop in 0..=9usize {
            assert_eq!(from_stream_hop(hop, hops), hops > 0 && hop == hops - 1, "{hop} of {hops}");
        }
    }
    assert!(!from_stream_hop(usize::MAX, 0));
    assert!(from_stream_hop(usize::MAX - 1, usize::MAX));
}

#[test]
fn the_data_handler_asks_which_hop_sent_it_before_it_keeps_anything() {
    let src = include_str!("../../capsule_net_anon/src/manager/inbound/data.rs");
    let at = |s: &str| src.find(s).unwrap_or(usize::MAX);
    assert!(at("from_stream_hop(hop, state.circuits[index].hops.len())") < at("if !from ||"));
    assert!(at("if !from ||") < at("CircuitStage::Dead"));
    assert!(at("CircuitStage::Dead") < at("stream.inbound.extend_from_slice(body)"));
    let route = include_str!("../../capsule_net_anon/src/manager/inbound/route.rs");
    assert!(route.contains("RELAY_DATA => data(state, index, hop, header.stream, body)"));
}
