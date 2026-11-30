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

//! How many lookups run at once, and a lookup that Tor going unavailable ends.

use super::world::{net, Faults};

#[test]
fn four_lookups_at_once_and_no_more() {
    let mut n = net(Faults::default(), |_| {});
    let host = n.address();
    for _ in 0..4 {
        assert!(n.open(host.as_bytes(), 80).is_ok());
    }
    assert_eq!(n.open(host.as_bytes(), 80), Err("table full"));
    n.run(60);
    /* The first to finish leaves a kept circuit, so the rest open on it. */
    let open =
        n.state.streams.iter().filter(|s| s.stage == crate::stream::StreamStage::Open).count();
    assert_eq!(open, 4, "all four reach the service");
    assert!(n.state.onion.is_empty());
}

/*
 * Tor becomes unavailable while a lookup runs: the lookup ends at its next
 * step with END reason 8 (NOROUTE), its circuits are destroyed at the
 * relays, and it never reaches the service.
 */
#[test]
fn a_lookup_in_flight_ends_when_tor_becomes_unavailable() {
    let mut n = net(Faults::default(), |_| {});
    n.world.meets = false;
    let id = n.open(n.address().as_bytes(), 80).unwrap();
    n.run(3);
    assert_eq!(n.stream(id).0, "opening", "the lookup is under way");
    let held: std::vec::Vec<u32> = n.state.circuits.iter().map(|c| c.id).collect();
    assert!(!held.is_empty());
    n.state.began = n.now;
    n.state.outdated = true;
    n.run(1);
    assert!(n.state.onion.is_empty(), "the lookup is gone");
    assert_eq!(n.stream(id).0, "ended 8");
    for c in held {
        assert!(n.world.destroyed.contains(&c), "circuit {c} was destroyed at the relays");
    }
    assert!(n.log().iter().any(|l| l.contains("onion lookup ended, tor unavailable")));
}
