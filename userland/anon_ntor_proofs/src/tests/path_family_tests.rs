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
//! Path family.

use crate::path::eligible::excluded;
use crate::path::{Family, Flags, Relay, Taken};

fn relay(address: [u8; 4], id: u8) -> Relay {
    Relay {
        address,
        or_port: 9001,
        rsa_identity: [id; 20],
        ed25519_identity: [id; 32],
        ntor_onion_key: [id; 32],
        flags: Flags {
            running: true,
            valid: true,
            fast: true,
            stable: true,
            guard: true,
            exit: true,
            authority: false,
            hsdir: false,
        },
        weight: 1000,
        exits_web: true,
        family: Family::NONE,
    }
}

fn taken(relay: &Relay) -> Taken {
    Taken { identity: relay.rsa_identity, address: relay.address, family: Family::NONE }
}

#[test]
fn the_same_relay_is_never_drawn_twice() {
    let a = relay([1, 2, 3, 4], 1);
    assert!(excluded(&a, &[taken(&a)]), "a path may not route through one relay twice");
}
#[test]
fn a_second_relay_in_the_same_slash_16_is_refused() {
    let first = relay([51, 13, 7, 9], 1);
    let neighbour = relay([51, 13, 200, 40], 2);
    assert!(excluded(&neighbour, &[taken(&first)]), "51.13.0.0/16 is already on the path");
}
