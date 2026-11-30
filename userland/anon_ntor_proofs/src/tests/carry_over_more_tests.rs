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

//! A refresh that keeps most of what it held, a reordered consensus, and an empty one.

use super::{entry, held};
use crate::batch::{batch_count, batch_entries};
use crate::directory::consensus::Entry;
use crate::manager::{carry_over, join};
use alloc::vec::Vec;

#[test]
fn a_refresh_asks_only_for_what_changed_and_drops_what_left() {
    /* The last hour's consensus named 0..1000; this one drops 0..10 and adds
     * 1000..1020. The 990 kept are carried; 20 are asked for; 10 are dropped. */
    let mut micro = held(&(0..1000).collect::<Vec<u16>>());
    let mut entries: Vec<Entry> = (10..1020).map(entry).collect();
    let missing = carry_over(&mut entries, &mut micro);
    assert_eq!(missing, 20);
    assert_eq!(micro.len(), 990, "a microdescriptor the consensus no longer names is dropped");
    let mut asked: Vec<u16> = Vec::new();
    for index in 0..batch_count(&entries[..missing]) {
        for e in batch_entries(&entries[..missing], index) {
            asked.push(u16::from_be_bytes([e.microdesc_digest[0], e.microdesc_digest[1]]));
        }
    }
    asked.sort_unstable();
    assert_eq!(asked, (1000..1020).collect::<Vec<u16>>(), "exactly the new ones, once each");
    assert_eq!(batch_count(&entries[..missing]), 1, "one request where there were eleven");
}

#[test]
fn the_reorder_changes_nothing_the_join_builds() {
    let mut micro = held(&(0..300).collect::<Vec<u16>>());
    let original: Vec<Entry> = (0..300).map(entry).collect();
    let (before, _) = join(&original, &micro);
    let mut entries = original.clone();
    entries.reverse();
    let missing = carry_over(&mut entries, &mut micro);
    assert_eq!(missing, 0, "every microdescriptor held");
    let (after, _) = join(&entries, &micro);
    let ids = |rs: &[crate::path::Relay]| {
        let mut v: Vec<[u8; 20]> = rs.iter().map(|r| r.rsa_identity).collect();
        v.sort_unstable();
        v
    };
    assert_eq!(ids(&before), ids(&after), "the same relays, in whatever order");
}

#[test]
fn an_empty_consensus_keeps_nothing() {
    let mut micro = held(&[1, 2, 3]);
    let mut entries: Vec<Entry> = Vec::new();
    assert_eq!(carry_over(&mut entries, &mut micro), 0);
    assert!(micro.is_empty());
}
