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

//! The class mask of a table after it opened (core::mask): the manifest, a grant
//! or a revoke changes the capability word of the process, and the table follows.
//! A class taken away takes its capabilities with it and can be made no
//! more; a class given back can be made again; a class still admitted keeps
//! its capabilities.

use super::core_rule::ipc::{receive, Received, TState};
use super::core_rule::life::{open, Held};
use super::core_rule::make::{make, MakeError, CLASS_IPC};
use super::core_rule::mask::{narrow, set_mask};
use super::core_rule::{step, Call, CapError, SlotRef, KIND_ENDPOINT};

const A: u32 = 1;
const B: u32 = 2;
const KEY: usize = 0xC000;
const IPC: u64 = 1 << CLASS_IPC;
const OTHER: u64 = 1 << 5;

fn held() -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, A, KEY, IPC | OTHER, 8);
    h
}

#[test]
fn a_class_taken_away_takes_its_capabilities_and_cannot_be_made() {
    let mut h = held();
    make(&mut h, A, KEY, KIND_ENDPOINT, 2).unwrap();
    step(&mut h.tables, &mut h.clock, A, Call::Copy { src: 2, dst: 3, rights: 1 }).unwrap();
    assert_eq!(set_mask(&mut h, A, KEY, OTHER), 2);
    assert_eq!(h.tables[A as usize].mask, OTHER);
    assert!(h.tables[A as usize].slots.iter().all(|s| s.is_none()));
    let refused = make(&mut h, A, KEY, KIND_ENDPOINT, 4);
    assert!(matches!(refused, Err(MakeError::Cap(CapError::ClassDenied))), "{refused:?}");
    assert_eq!(set_mask(&mut h, A, KEY, IPC | OTHER), 0);
    assert!(make(&mut h, A, KEY, KIND_ENDPOINT, 4).is_ok(), "given back, made again");
}

#[test]
fn a_thread_waiting_through_a_removed_slot_runs_again() {
    let mut h = held();
    make(&mut h, A, KEY, KIND_ENDPOINT, 2).unwrap();
    assert_eq!(receive(&h.tables, &mut h.ipc, &mut h.clock, A, 2, 0), Ok(Received::Blocked));
    set_mask(&mut h, A, KEY, OTHER);
    assert_eq!(h.ipc.th[A as usize], TState::Running);
}

#[test]
fn what_another_process_derived_stays_and_hangs_off_no_removed_slot() {
    let mut h = held();
    open(&mut h, B, KEY + 1, IPC, 8);
    make(&mut h, A, KEY, KIND_ENDPOINT, 2).unwrap();
    let root = h.tables[A as usize].slots[2].unwrap();
    h.tables[B as usize].slots[1] = Some(super::core_rule::Cap {
        parent: Some(SlotRef { pid: A, handle: 2 }),
        born: root.born + 1,
        ..root
    });
    // Built by hand: the derivation index made again from the parents.
    super::core_rule::links::rebuild(&mut h.tables);
    set_mask(&mut h, A, KEY, OTHER);
    assert_eq!(h.tables[B as usize].slots[1].unwrap().parent, None);
}

#[test]
fn a_stale_key_changes_nothing() {
    let mut h = held();
    make(&mut h, A, KEY, KIND_ENDPOINT, 2).unwrap();
    assert_eq!(set_mask(&mut h, A, KEY + 7, 0), 0);
    assert_eq!(h.tables[A as usize].mask, IPC | OTHER);
    assert!(h.tables[A as usize].slots[2].is_some());
}

#[test]
fn narrow_is_set_masks_table_work_and_ticks_once_a_delete() {
    let mut h = held();
    make(&mut h, A, KEY, KIND_ENDPOINT, 2).unwrap();
    step(&mut h.tables, &mut h.clock, A, Call::Copy { src: 2, dst: 3, rights: 1 }).unwrap();
    let before = h.clock;
    assert_eq!(narrow(&mut h.tables, &mut h.clock, A, OTHER), 2);
    assert_eq!(h.clock, before + 2, "each capability went through a step");
    assert_eq!(h.tables[A as usize].mask, OTHER);
    assert!(h.tables[A as usize].slots.iter().all(|s| s.is_none()));
    assert_eq!(narrow(&mut h.tables, &mut h.clock, A, OTHER), 0, "nothing left to shut out");
}

#[test]
fn a_spent_clock_still_takes_the_capabilities_and_does_not_tick() {
    let mut h = held();
    make(&mut h, A, KEY, KIND_ENDPOINT, 2).unwrap();
    h.clock = u64::MAX;
    assert_eq!(narrow(&mut h.tables, &mut h.clock, A, OTHER), 1);
    assert_eq!(h.clock, u64::MAX);
    assert!(h.tables[A as usize].slots.iter().all(|s| s.is_none()));
}

#[test]
fn an_admitted_class_keeps_its_capabilities() {
    let mut h = held();
    make(&mut h, A, KEY, KIND_ENDPOINT, 2).unwrap();
    let ep = h.tables[A as usize].slots[2].unwrap();
    h.tables[A as usize].slots[4] = Some(super::core_rule::Cap { class: 5, ..ep });
    h.tables[A as usize].slots[5] = Some(super::core_rule::Cap { class: 64, ..ep });
    super::core_rule::links::rebuild(&mut h.tables);
    assert_eq!(set_mask(&mut h, A, KEY, IPC | 1 << 63), 2, "class 5 and the out-of-range class go");
    assert_eq!(h.tables[A as usize].slots[2], Some(ep), "the IPC endpoint stays");
}
