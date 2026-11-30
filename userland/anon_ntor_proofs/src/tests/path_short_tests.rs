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
//! Join.
//! Naming the hop a relay set cannot fill, which the directory says when a
//! whole consensus draws no path.

use crate::path::{short_of, Family, Flags, Relay, Weights};
use alloc::vec::Vec;

fn relay(id: u8) -> Relay {
    Relay {
        address: [10, id, 0, 1],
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

fn flat() -> Weights {
    Weights {
        wgg: 10_000,
        wgd: 10_000,
        wmg: 10_000,
        wmd: 10_000,
        wme: 10_000,
        wmm: 10_000,
        wee: 10_000,
        wed: 10_000,
    }
}

fn pool() -> Vec<Relay> {
    (1..=6).map(relay).collect()
}

#[test]
fn a_set_with_every_hop_filled_is_short_of_nothing() {
    assert_eq!(short_of(&pool(), &flat()), None);
}

#[path = "path_short_more_tests.rs"]
mod path_short_more_tests;
