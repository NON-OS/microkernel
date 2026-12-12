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

//! The order of sealed lists (seal_order.rs): an older generation never
//! replaces a newer one, and the roots of a seal and its generation are
//! read in one hold of the table lock. Two seals racing on two cores are
//! modelled step by step: an enrol of X sealing while Settings removes R
//! and seals, in each order the lock allows and each order their HMACs
//! finish in.

use core::sync::atomic::AtomicU64;
use std::sync::Mutex;

use super::release_rule::Pin;
use super::restore_fixture::{empty, pin};
use super::seal_order::{replaces, snapshot, Snapshot};
use super::table::Table;

const X: [u8; 32] = [0x11; 32];
const R: [u8; 32] = [0x22; 32];

fn roots(s: &Snapshot) -> Vec<[u8; 32]> {
    s.held[..s.n].iter().map(|(r, _)| *r).collect()
}

/// The list kept for the shell after `done` finish in that order, each
/// kept by the rule of latest.rs.
fn kept_after<'a>(done: &[&'a Snapshot]) -> &'a Snapshot {
    let mut kept: Option<&Snapshot> = None;
    for s in done {
        if replaces(kept.map(|k| k.generation), s.generation) {
            kept = Some(s);
        }
    }
    kept.expect("a list kept")
}

fn insert(t: &Mutex<Table>, root: [u8; 32], p: Pin) {
    t.lock().unwrap().insert_pinned(root, p).expect("a free slot");
}

#[test]
fn an_older_generation_never_replaces_a_newer_one() {
    assert!(replaces(None, 1), "the first list of a boot not kept");
    assert!(replaces(Some(5), 6));
    for older in [0, 4, 5] {
        assert!(!replaces(Some(5), older), "generation {older} replaced 5");
    }
    assert!(!replaces(Some(u64::MAX), 3));
}

#[test]
fn each_snapshot_takes_its_own_next_generation() {
    let counter = AtomicU64::new(7);
    let t = empty();
    let a = snapshot(&t, &counter);
    let b = snapshot(&t, &counter);
    assert_eq!((a.generation, b.generation), (8, 9), "a generation taken twice");
}

#[test]
fn the_list_kept_never_holds_a_root_removed_before_the_later_seal() {
    // Enrolled already: R. APPLY_ENROL inserts X and seals (A); REMOVE_ROOT
    // takes R out and seals (B). B snapshots after the removal; A
    // snapshots before it (first interleaving) or after it (second).
    for a_before_removal in [true, false] {
        for b_finishes_first in [true, false] {
            let table = Mutex::new(empty());
            let counter = AtomicU64::new(0);
            insert(&table, R, pin(1));
            insert(&table, X, pin(2));
            let mut a = None;
            if a_before_removal {
                a = Some(snapshot(&table.lock().unwrap(), &counter));
            }
            assert!(table.lock().unwrap().remove_pinned(&R).is_some());
            if a.is_none() {
                a = Some(snapshot(&table.lock().unwrap(), &counter));
            }
            let a = a.unwrap();
            let b = snapshot(&table.lock().unwrap(), &counter);
            assert!(b.generation > a.generation, "the later table under an older generation");
            let order = if b_finishes_first { [&b, &a] } else { [&a, &b] };
            let kept = kept_after(&order);
            assert_eq!(
                roots(kept),
                vec![X],
                "R kept back ({a_before_removal}, {b_finishes_first})"
            );
        }
    }
}
