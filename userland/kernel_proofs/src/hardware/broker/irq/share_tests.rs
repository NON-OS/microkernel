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

// How one MSI-X claim shares its broker vectors, as
// src/hardware/broker/irq/bind/msix_share.rs gives it and the bind, route
// and teardown use it: at most 16 vectors to a claim, every entry asked
// for pointed at one of them, and each entry torn down with the grant of
// its vector, once.

extern crate std;

use std::collections::BTreeSet;
use std::vec::Vec;

use super::msix_share::{entries_of, granted, vector_for, MSIX_CLAIM_MAX};
use crate::arch::interrupt::broker::BROKER_VEC_COUNT;

const MSIX: &str = include_str!("../../../../../../src/hardware/broker/irq/bind/msix.rs");
const ROUTE: &str = include_str!("../../../../../../src/hardware/broker/irq/bind/msix_route.rs");
const TEARDOWN: &str = include_str!("../../../../../../src/hardware/broker/irq/bind/teardown.rs");

/// The entries each grant of a run of `asked` tears down, in a table of
/// `table` entries.
fn torn(asked: usize, table: u16) -> Vec<BTreeSet<u16>> {
    (0..granted(asked) as u16).map(|v| entries_of(v, table, BROKER_VEC_COUNT).collect()).collect()
}

#[test]
fn a_claim_is_given_at_most_sixteen_vectors() {
    assert_eq!(MSIX_CLAIM_MAX, 16);
    for (asked, given) in [(1, 1), (2, 2), (15, 15), (16, 16), (17, 16), (33, 16), (64, 16)] {
        assert_eq!(granted(asked), given, "a bind asking {asked}");
    }
    assert_eq!(granted(0), 0);
    assert!((0..=BROKER_VEC_COUNT).all(|n| granted(n) <= MSIX_CLAIM_MAX && granted(n) <= n));
}

#[test]
fn every_entry_asked_for_is_pointed_at_a_vector_of_the_claim() {
    for asked in [1usize, 16, 17, 64] {
        let n = granted(asked);
        let mut used = BTreeSet::new();
        for entry in 0..asked {
            let v = vector_for(entry, n);
            assert!(v < n, "entry {entry} of {asked} at vector {v} of {n}");
            used.insert(v);
        }
        assert_eq!(used.len(), n, "a vector of {asked} serves no entry");
    }
    // Below the cap each entry has a vector of its own, as before a share.
    assert!((0..16).all(|e| vector_for(e, granted(16)) == e));
    assert_eq!(vector_for(16, granted(17)), 0);
    assert_eq!(vector_for(63, granted(64)), 15);
}

#[test]
fn each_entry_asked_for_is_torn_down_by_one_grant_its_own_vector() {
    for asked in [1usize, 16, 17, 64] {
        for table in [asked as u16, 64, 2048] {
            let grants = torn(asked, table);
            for entry in 0..asked as u16 {
                let by: Vec<usize> =
                    (0..grants.len()).filter(|&g| grants[g].contains(&entry)).collect();
                assert_eq!(
                    by,
                    [vector_for(entry.into(), granted(asked))],
                    "entry {entry} of {asked}"
                );
            }
        }
    }
}

#[test]
fn a_teardown_stays_inside_the_table_and_what_a_bind_programs() {
    for asked in [1usize, 16, 17, 64] {
        for table in [1u16, 5, 16, 17, 64, 2048, u16::MAX] {
            for set in torn(asked, table) {
                assert!(set.iter().all(|&e| e < table && usize::from(e) < BROKER_VEC_COUNT));
            }
        }
    }
    assert_eq!(entries_of(3, 64, BROKER_VEC_COUNT).collect::<Vec<_>>(), [3, 19, 35, 51]);
    assert_eq!(entries_of(3, 20, BROKER_VEC_COUNT).collect::<Vec<_>>(), [3, 19]);
    assert_eq!(entries_of(0, 1, BROKER_VEC_COUNT).collect::<Vec<_>>(), [0]);
    assert_eq!(entries_of(5, 4, BROKER_VEC_COUNT).count(), 0);
}

#[test]
fn the_bind_takes_and_frees_only_the_vectors_given() {
    let body = &MSIX[MSIX.find("fn bind_msix").expect("bind_msix")..];
    assert!(body.contains("let n = granted(asked);"));
    assert!(body.contains("slots::try_alloc_contiguous(n)"));
    assert!(body.contains("slots::free_contiguous(base_slot, n)"));
    assert!(body.contains("program_routed(&handle, &msix, base_vector, n, asked)"));
    assert!(!body.contains("try_alloc_contiguous(asked)"));
}

#[test]
fn a_capped_claim_is_said_in_plain_words() {
    let body = &MSIX[MSIX.find("if n < asked {").expect("the cap is said")..];
    let line = &body[..body.find(");").expect("the line")];
    assert!(line.contains("crate::log::info!"));
    assert!(line.contains("MSI-X vectors, given {}: its other entries share them"));
}

#[test]
fn the_route_makes_one_message_a_vector_and_programs_every_entry() {
    let body = &ROUTE[ROUTE.find("fn program_routed").expect("program_routed")..];
    assert!(body.contains("for i in 0..n {"));
    assert!(body.contains("(0..entries).map(|e| routed[vector_for(e, n)].msg)"));
    assert!(body.contains("Ok(routed.iter().map(|r| r.irte).collect())"));
}

#[test]
fn a_grant_tears_down_every_entry_of_its_vector() {
    let body = &TEARDOWN[TEARDOWN.find("fn teardown_msix_vector").expect("teardown")..];
    let body = &body[..body.find("\n}\n").expect("its end")];
    assert!(
        body.contains("for entry in entries_of(device_vector, msix.table_size, BROKER_VEC_COUNT)")
    );
    assert!(body.contains("teardown_vector(&handle.address, &msix, &handle.bars, entry)"));
    assert!(!body.contains("&handle.bars, device_vector)"));
}
