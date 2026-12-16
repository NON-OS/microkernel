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
//! The network choice of the person as nonos_route_choice maps it, over every
//! byte the store could hold: Direct only from the Direct byte, Nym for
//! anything unknown or unread, and writers take only the three known bytes.

use crate::route_choice::{choice, Choice, Chosen, How};
use nonos_policy_proto::route;

#[test]
fn every_stored_byte_maps_and_only_the_direct_byte_is_direct() {
    for b in 0..=255u8 {
        let c = choice(Some(b));
        assert_eq!(c.choice.is_direct(), b == route::DIRECT && cfg!(feature = "direct-route"));
        match b {
            #[cfg(feature = "direct-route")]
            route::DIRECT => assert_eq!(c, Chosen { choice: Choice::Direct, how: How::Stored }),
            // A release build has no Direct: the stored byte is the Nym mixnet.
            #[cfg(not(feature = "direct-route"))]
            route::DIRECT => assert_eq!(c, Chosen { choice: Choice::Nym, how: How::NotBuilt }),
            route::TOR => assert_eq!(c, Chosen { choice: Choice::Tor, how: How::Stored }),
            route::NYM => assert_eq!(c, Chosen { choice: Choice::Nym, how: How::Stored }),
            _ => assert_eq!(c, Chosen { choice: Choice::Nym, how: How::Unknown }, "byte {b}"),
        }
    }
}

#[test]
fn a_store_that_does_not_answer_is_nym() {
    assert_eq!(choice(None), Chosen { choice: Choice::Nym, how: How::Unread });
}

#[test]
fn writers_take_only_the_known_bytes_this_build_carries_and_each_round_trips() {
    let carries_direct = cfg!(feature = "direct-route");
    for b in 0..=255u8 {
        match Choice::from_known(b) {
            Some(c) => {
                assert!(route::known(b));
                assert_eq!(c.byte(), b);
                assert_eq!(choice(Some(b)).choice, c);
            }
            None if b == route::DIRECT => assert!(!carries_direct, "Direct refused"),
            None => assert!(!route::known(b), "byte {b} refused but known"),
        }
    }
    // A release build refuses a writer Direct.
    let taken = [route::NYM, route::TOR, route::DIRECT].map(Choice::from_known);
    assert_eq!(taken.iter().flatten().count(), if cfg!(feature = "direct-route") { 3 } else { 2 });
}
