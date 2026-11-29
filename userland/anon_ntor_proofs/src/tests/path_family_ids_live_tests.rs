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

//! The live pair: hashed to their `m` lines, one family in two /16s, kept off one path.

use super::path_family_ids_entries::entries;
use super::{microdescs, FAMILY};
use crate::manager::join;
use crate::path::{candidates, Family, Position, Relay, Taken};
use crate::sha256::digest as sha256;
use crate::tests::path_pool::flat;
use alloc::vec::Vec;

fn pair() -> (Relay, Relay) {
    let (relays, _) = join(&entries(), &microdescs());
    assert_eq!(relays.len(), 2, "both entries joined to their microdescriptors");
    let guard = relays.iter().find(|r| r.address == [79, 137, 34, 95]).expect("guard").clone();
    let exit = relays.iter().find(|r| r.address == [147, 90, 234, 34]).expect("exit").clone();
    (guard, exit)
}

#[test]
fn each_live_microdescriptor_hashes_to_its_m_line_and_carries_its_family() {
    let held = microdescs();
    let named: Vec<[u8; 32]> = entries().iter().map(|e| e.microdesc_digest).collect();
    for (digest, micro) in &held {
        assert!(named.contains(digest), "a microdescriptor the consensus names");
        assert_eq!(micro.family_ids, alloc::vec![sha256(FAMILY)]);
    }
}

#[test]
fn the_two_relays_are_one_family_in_two_sixteens() {
    let (guard, exit) = pair();
    assert_ne!(guard.address[..2], exit.address[..2], "the /16 rule does not separate them");
    assert!(guard.family.shares(&exit.family));
    assert!(exit.family.shares(&guard.family));
    assert_eq!(guard.family.ids().len(), 1);
}

#[test]
fn a_family_member_on_the_path_keeps_the_other_off_it() {
    let (guard, exit) = pair();
    let pool = alloc::vec![guard.clone(), exit.clone()];
    let (with_family, _) = candidates(&pool, &flat(), Position::Exit, &[Taken::hop(&guard)]);
    assert!(with_family.is_empty(), "the exit is the guard's family");
    /* The same draw with the family not known: the /16 rule lets it through,
     * which is the path this change closes. */
    let blind =
        Taken { identity: guard.rsa_identity, address: guard.address, family: Family::NONE };
    let (without, _) = candidates(&pool, &flat(), Position::Exit, &[blind]);
    assert_eq!(without.len(), 1);
    assert_eq!(without[0].address, exit.address);
}
