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

//! A simulated relay and the link specifiers that name it.

use std::vec;
use std::vec::Vec;

use crate::path::{Family, Flags, Relay};

use super::keys;
use super::net::SimRelay;

/// A relay's link specifiers as the descriptor and INTRODUCE1 write them.
pub fn specs(relay: &Relay) -> Vec<u8> {
    let mut out = vec![3u8, 0, 6];
    out.extend_from_slice(&relay.address);
    out.extend_from_slice(&relay.or_port.to_be_bytes());
    out.extend_from_slice(&[2, 20]);
    out.extend_from_slice(&relay.rsa_identity);
    out.extend_from_slice(&[3, 32]);
    out.extend_from_slice(&relay.ed25519_identity);
    out
}

/// A relay numbered `i`, every flag a lookup needs, on its own /16.
pub fn relay(i: u32) -> SimRelay {
    let (onion, ntor_key) = keys::x25519("relay-ntor", i);
    let ed = ed25519_dalek::SigningKey::from_bytes(&keys::bytes32("relay-ed", i))
        .verifying_key()
        .to_bytes();
    let mut rsa = [0u8; 20];
    rsa.copy_from_slice(&keys::bytes32("relay-rsa", i)[..20]);
    SimRelay {
        relay: Relay {
            address: [10, i as u8, 0, 1],
            or_port: 9001,
            rsa_identity: rsa,
            ed25519_identity: ed,
            ntor_onion_key: ntor_key,
            flags: Flags {
                running: true,
                valid: true,
                fast: true,
                stable: true,
                guard: true,
                exit: false,
                authority: false,
                hsdir: true,
            },
            weight: 1000,
            exits_web: false,
            family: Family::NONE,
        },
        onion,
        holds: false,
        refuse: None,
        intro_index: None,
        garbage: false,
        listed: true,
    }
}
