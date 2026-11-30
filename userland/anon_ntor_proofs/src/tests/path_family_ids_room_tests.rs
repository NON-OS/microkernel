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

//! A relay naming more family IDs than there is room for is left out.

use super::microdescs;
use super::path_family_ids_entries::entries;
use crate::directory::consensus::Entry;
use crate::directory::microdesc::Microdesc;
use crate::manager::join;
use crate::path::{Family, Flags, FAMILY_MAX};

#[test]
fn a_relay_with_more_family_ids_than_room_is_left_out() {
    let mut micro = microdescs();
    let many = Microdesc {
        ntor_onion_key: [9; 32],
        ed25519_identity: [9; 32],
        family_ids: (0..=FAMILY_MAX as u8).map(|i| [i; 32]).collect(),
        ..Microdesc::default()
    };
    micro.push(([0xee; 32], many));
    micro.sort_by_key(|(digest, _)| *digest);
    let mut entries = entries();
    entries.push(Entry {
        rsa_identity: [9; 20],
        address: [10, 9, 0, 1],
        or_port: 9001,
        microdesc_digest: [0xee; 32],
        flags: Flags { running: true, valid: true, fast: true, ..Flags::default() },
        weight: 1000,
    });
    let (relays, _) = join(&entries, &micro);
    assert_eq!(relays.len(), 2, "a relay with more family IDs than room is left out");
    assert!(relays.iter().all(|r| r.address != [10, 9, 0, 1]));
    assert!(Family::of(&[0; FAMILY_MAX + 1]).is_none());
}
