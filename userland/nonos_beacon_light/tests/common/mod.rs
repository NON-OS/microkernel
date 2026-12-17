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

//! Mainnet light client data from a public beacon node: the bootstrap at
//! the first slot of period 1937, the updates of periods 1937 to 1939, and
//! a finality update signed in period 1939.

use nonos_beacon_light::{parse_bootstrap, parse_finality, parse_updates, Store, Update};

pub const BOOTSTRAP: &[u8] = include_bytes!("../fixtures/bootstrap_15867904.json");
pub const UPDATES: &[u8] = include_bytes!("../fixtures/updates_1937.json");
pub const FINALITY: &[u8] = include_bytes!("../fixtures/finality_15891912.json");

/// The root of the beacon block at slot 15867904.
pub const CHECKPOINT: [u8; 32] =
    hex32("173df03aed0a96410ca4008cfd5b571d7ec951c0fe5ebbf6bd1fc63f8e0b4e44");

pub const fn hex32(s: &str) -> [u8; 32] {
    let b = s.as_bytes();
    let mut out = [0; 32];
    let mut i = 0;
    while i < 32 {
        out[i] = nib(b[2 * i]) << 4 | nib(b[2 * i + 1]);
        i += 1;
    }
    out
}

const fn nib(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => c - b'0',
        _ => c - b'a' + 10,
    }
}

pub fn bootstrapped() -> Store {
    Store::bootstrap(&CHECKPOINT, parse_bootstrap(BOOTSTRAP).unwrap()).unwrap()
}

pub fn updates() -> Vec<Update> {
    parse_updates(UPDATES).unwrap()
}

/// The store after the three updates: finalized in period 1939.
pub fn walked() -> Store {
    let mut store = bootstrapped();
    for u in updates() {
        store.apply(u).unwrap();
    }
    store
}

pub fn finality() -> Update {
    parse_finality(FINALITY).unwrap()
}
