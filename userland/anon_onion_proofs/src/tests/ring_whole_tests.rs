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

//! A directory is Ready on its first batch of microdescriptors and takes
//! the rest one batch a turn. A lookup on a relay set lacking the HSDirs
//! that hold the descriptor asks only others, and none has it; a lookup
//! opened before every batch was asked for waits, and picks its HSDirs
//! from the whole set once it is there.

use alloc::vec::Vec;

use super::world::{net, Faults, Net};
use crate::manager::ring_rule::{ring_whole, widens};

/// The net, with the HSDirs holding the descriptor left out of the relays held.
fn without_holders() -> (Net, Vec<crate::path::Relay>) {
    let mut holders = Vec::new();
    let mut n = net(Faults::default(), |relays| {
        holders = relays.iter().filter(|r| r.holds).map(|r| r.relay.ed25519_identity).collect();
    });
    let whole = n.state.relays.clone();
    n.state.relays.retain(|r| !holders.contains(&r.ed25519_identity));
    assert!(n.state.relays.len() < whole.len(), "some HSDirs held it");
    (n, whole)
}

#[test]
fn a_ring_lacking_the_holders_finds_no_descriptor() {
    let (mut n, _) = without_holders();
    let host = n.address();
    let id = n.open(host.as_bytes(), 80).expect("the open is taken");
    for _ in 0..12 {
        n.run(10);
        n.pass(15);
    }
    assert!(n.stream(id).0.starts_with("ended"), "{:?}", n.stream(id).0);
    let log = n.log();
    let said = |l: &str| log.iter().any(|x| x.contains(l));
    assert!(said("onion descriptor not found at any responsible hsdir"), "{log:#?}");
}

#[test]
fn a_lookup_waits_for_every_batch_then_reaches_the_service() {
    let (mut n, whole) = without_holders();
    (n.state.missing, n.state.dir.micro) = (200, 1);
    let host = n.address();
    let id = n.open(host.as_bytes(), 80).expect("the open is taken");
    n.run(20);
    assert_eq!(n.stream(id).0, "opening", "it waits");
    let log = n.log();
    assert!(!log.iter().any(|l| l.contains("hsdir")), "no HSDir asked yet: {log:#?}");

    n.state.relays = whole;
    n.state.dir.micro = 3;
    n.run(40);
    assert_eq!(n.stream(id).0, "open", "the service answered CONNECTED");
    let log = n.log();
    assert!(log.iter().any(|l| l.contains("onion lookup has the whole hsdir ring for stream")));
}

#[test]
fn the_ring_is_whole_once_every_batch_was_asked_for() {
    assert!(ring_whole(false, 0, 0), "nothing missing");
    assert!(!ring_whole(false, 1, 93), "two batches, one asked");
    assert!(ring_whole(false, 2, 93));
    assert!(ring_whole(false, 3, 184) && !ring_whole(false, 1, 184));
    assert!(ring_whole(true, 0, 10_000), "a refresh keeps the whole set it had");
    assert!(widens(true, false, 1, 10_014), "Ready on part of the relays");
    assert!(!widens(true, false, 109, 10_014), "every batch asked");
    assert!(!widens(false, false, 1, 10_014), "not Ready: the bootstrap fetches");
    assert!(!widens(true, true, 1, 10_014), "a refresh fetches its own");
}

#[test]
fn a_ready_directory_takes_its_next_batch_before_its_next_fetch() {
    let at = |p: &str| {
        let path =
            std::format!("{}/../capsule_net_anon/src/manager/{p}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{p}: {e}"))
    };
    let tick = at("dir_tick.rs");
    let widen = tick.find("return dir_join::widen(state);").expect("dir_tick widens");
    assert!(widen < tick.find("if now < state.retry_after").unwrap(), "not held to the next fetch");
    assert!(at("dir_join.rs").contains("(state.relays, state.exits.ports) = join(&state.entries, &state.micro);\n    }\n    if batch.last"));
}
