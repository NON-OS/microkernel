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
//! Any batch net.nym could hand the City, put back into messages and each
//! handled as a peer sent it, with a visit open so parts are taken: never
//! a panic, no message past JOIN_MAX, no more than one review taken from
//! one message, and never more peers than the list holds.

#![no_main]

use city_agora::nymwire::{Joiner, JOIN_MAX};
use city_agora::{Address, Agora, Own, PEERS_MAX};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let mut agora = Agora::new("fuzz");
    agora.me = Some(Address { identity: [4; 32], encryption: [5; 32], gateway: [6; 32] });
    let peer = Address { identity: [1; 32], encryption: [2; 32], gateway: [3; 32] };
    let _ = agora.visit(peer, [9; 16]);
    let own = Own { log_id: [7; 16], log: &[], records: 0 };
    let mut joiner = Joiner::new();
    for (at, half) in data.chunks(data.len() / 2 + 1).enumerate() {
        for (n, message) in joiner.take(half).iter().enumerate() {
            assert!(message.len() <= JOIN_MAX);
            let out = agora.on_message(message, &own, (at * 1000 + n) as u64);
            assert!(out.reviews.len() <= 1);
            assert!(agora.peers.len() <= PEERS_MAX);
        }
    }
});
