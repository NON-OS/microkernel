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

//! A thread waiting on a notification through a slot that a delete, move
//! or revoke empties is unlisted and woken at once (core::notice::released),
//! not left asleep until a recheck and then woken by whatever object takes
//! the index next. A sweep frees no index a thread is listed on.

use super::core_rule::ipc::ix;
use super::core_rule::life::{open, run, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::notice::{released, signal, wait};
use super::core_rule::sweep::sweep;
use super::core_rule::{Call, KIND_NOTIFICATION};

const P: u32 = 1;
const K: usize = 0xA000;
const T1: u32 = 11;
const T2: u32 = 12;

fn world() -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, P, K, 1 << CLASS_IPC, 8);
    join(&mut h, P, K, T1);
    join(&mut h, P, K, T2);
    make(&mut h, P, K, KIND_NOTIFICATION, 1).unwrap();
    h
}

#[test]
fn a_deleted_slot_releases_its_waiters_and_only_them() {
    let mut h = world();
    let rights = h.tables[P as usize].slots[1].unwrap().rights;
    run(&mut h, P, K, Call::Copy { src: 1, dst: 2, rights }).unwrap();
    assert_eq!(wait(&mut h, P, K, T1, 1, true), Ok(0));
    assert_eq!(wait(&mut h, P, K, T2, 2, true), Ok(0));
    run(&mut h, P, K, Call::Delete { slot: 1 }).unwrap();
    assert_eq!(released(&mut h), vec![T1]);
    assert!(h.waits.via[T1 as usize].is_none());
    assert!(h.waits.via[T2 as usize].is_some(), "its own slot still holds the notification");
    assert_eq!(released(&mut h), Vec::<u32>::new(), "released once");
}

#[test]
fn a_moved_slot_releases_its_waiter() {
    let mut h = world();
    assert_eq!(wait(&mut h, P, K, T1, 1, true), Ok(0));
    run(&mut h, P, K, Call::Move { src: 1, dst: 3 }).unwrap();
    assert_eq!(released(&mut h), vec![T1]);
    assert!(h.waits.via.iter().all(Option::is_none));
}

#[test]
fn a_released_waiter_is_not_woken_by_the_next_object_at_its_index() {
    let mut h = world();
    let first = h.tables[P as usize].slots[1].unwrap().object;
    assert_eq!(wait(&mut h, P, K, T1, 1, true), Ok(0));
    run(&mut h, P, K, Call::Delete { slot: 1 }).unwrap();
    released(&mut h);
    h.objects.give_back(first);
    make(&mut h, P, K, KIND_NOTIFICATION, 1).unwrap();
    assert_eq!(ix(h.tables[P as usize].slots[1].unwrap().object), ix(first), "the index again");
    assert_eq!(signal(&mut h, P, K, P, 1, 1).unwrap(), Vec::<u32>::new());
}

#[test]
fn a_sweep_frees_no_index_a_thread_is_listed_on() {
    let mut h = world();
    let i = ix(h.tables[P as usize].slots[1].unwrap().object);
    assert_eq!(wait(&mut h, P, K, T1, 1, true), Ok(0));
    h.tables[P as usize].slots[1] = None;
    let freed =
        sweep(&mut h.objects, &h.tables, &mut h.ipc, &mut h.notes, &h.waits.note, &mut h.quota);
    assert!(h.objects.in_use(i), "listed on, kept ({freed} freed)");
    released(&mut h);
    sweep(&mut h.objects, &h.tables, &mut h.ipc, &mut h.notes, &h.waits.note, &mut h.quota);
    assert!(!h.objects.in_use(i), "unlisted, freed");
}

const CALLS: &str = include_str!("../../../../src/capabilities/calls.rs");

/// The wait loop of the kernel: a wait refused on a later look (its capability
/// went) unlists the thread before it returns, so no listing outlives it.
#[test]
fn a_refused_wait_leaves_no_listing() {
    let flat: String = CALLS.split_whitespace().collect();
    let wait = flat.find("pubfnwait(c:&Caller").expect("wait");
    let unlist =
        flat[wait..].find("ifgot.is_err(){with(|h|h.waits.unlist(c.tid));}").expect("unlist");
    let bail = flat[wait..].find("letbits=got.map_err(Fail::Refused)?;").expect("bail");
    assert!(unlist < bail);
}

const TABLE_OPS: &str = include_str!("../../../../src/process/core/table/ops.rs");

/// A waiting thread sees itself end from the record it holds, with no table
/// scan; the table marks a record Terminated before it lets go of it, so a
/// thread the table no longer holds still reads as ended.
#[test]
fn a_waiting_thread_sees_its_end_without_a_table_scan() {
    let flat: String = CALLS.split_whitespace().collect();
    let ended = flat.find("fnended(c:&Caller)->bool{").expect("ended");
    let body = &flat[ended..ended + flat[ended..].find('}').expect("end of ended")];
    assert!(body.contains(
        "matches!(*c.me.state.lock(),ProcessState::Zombie(_)|ProcessState::Terminated(_))"
    ));
    assert!(!flat.contains("find_by_pid"), "no scan in the wait loop");
    assert!(flat.contains("letout=ended(c);"));
    let ops: String = TABLE_OPS.split_whitespace().collect();
    let mark = ops.find("*inner[pos].state.lock()=ProcessState::Terminated(0);").expect("mark");
    let drop = ops.find("letgone=inner.remove(pos);").expect("remove");
    assert!(mark < drop, "marked before it leaves the table");
    assert_eq!(ops.matches("inner.remove(").count(), 1, "the one way out");
}
