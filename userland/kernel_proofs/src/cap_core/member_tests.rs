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

//! The table of a process lives as long as the process (core::life::join and
//! leave): the leader ending first leaves it to its threads, the last pid
//! of the process to end closes it, and a pid that leaves twice, or a
//! stale leave after the pid was reused, changes nothing.

use super::core_rule::life::{open, run, Held};
use super::core_rule::member::{join, leave};
use super::core_rule::ipc::NO_TABLE;
use super::core_rule::waits::Refused;
use super::core_rule::{Call, Cap, CapError, KIND_ENDPOINT};

const LEADER: u32 = 4;
const PROC_A: usize = 0xA000;
const T1: u32 = 9;
const T2: u32 = 11;
const PROC_B: usize = 0xB000;

fn cap(object: u64) -> Option<Cap> {
    Some(Cap { object, kind: KIND_ENDPOINT, class: 2, rights: 0xF, badge: 0, parent: None, born: 0 })
}

fn held() -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, LEADER, PROC_A, u64::MAX, 8);
    h.tables[LEADER as usize].slots[1] = cap(1);
    join(&mut h, LEADER, PROC_A, T1);
    join(&mut h, LEADER, PROC_A, T2);
    h
}

#[test]
fn the_leader_ending_first_leaves_the_table_to_its_threads() {
    let mut h = held();
    assert!(!leave(&mut h, LEADER, PROC_A, LEADER));
    assert!(h.owned(LEADER, PROC_A));
    assert_eq!(run(&mut h, LEADER, PROC_A, Call::Copy { src: 1, dst: 2, rights: 1 }), Ok(()));
}

#[test]
fn the_last_pid_of_the_process_to_end_closes_the_table() {
    let mut h = held();
    assert!(!leave(&mut h, LEADER, PROC_A, T1));
    assert!(!leave(&mut h, LEADER, PROC_A, LEADER));
    assert!(leave(&mut h, LEADER, PROC_A, T2));
    assert!(!h.tables[LEADER as usize].live);
    assert!(h.tables[LEADER as usize].slots.is_empty(), "its slots deleted");
    assert_eq!(run(&mut h, LEADER, PROC_A, Call::Delete { slot: 1 }), Err(Refused::Cap(CapError::NoCaller)));
}

#[test]
fn a_pid_leaving_twice_does_not_count_for_another() {
    let mut h = held();
    assert!(!leave(&mut h, LEADER, PROC_A, T1));
    assert!(!leave(&mut h, LEADER, PROC_A, T1));
    assert!(!leave(&mut h, LEADER, PROC_A, LEADER));
    assert!(h.owned(LEADER, PROC_A), "T2 still runs");
}

#[test]
fn a_thread_joins_once_and_only_its_own_process() {
    let mut h = held();
    join(&mut h, LEADER, PROC_A, T1);
    join(&mut h, LEADER, PROC_B, 13);
    assert_eq!(h.members[LEADER as usize], vec![LEADER, T1, T2]);
}

#[test]
fn a_stale_leave_after_reuse_does_not_touch_the_new_process() {
    let mut h = Held::new(0, 0);
    open(&mut h, LEADER, PROC_A, u64::MAX, 8);
    assert!(leave(&mut h, LEADER, PROC_A, LEADER));
    open(&mut h, LEADER, PROC_B, u64::MAX, 8);
    h.tables[LEADER as usize].slots[1] = cap(2);
    assert!(!leave(&mut h, LEADER, PROC_A, LEADER));
    assert!(!leave(&mut h, LEADER, PROC_A, T1));
    assert!(h.owned(LEADER, PROC_B));
    assert_eq!(run(&mut h, LEADER, PROC_B, Call::Delete { slot: 1 }), Ok(()));
}

#[test]
fn a_thread_of_an_earlier_process_at_the_pid_joins_nothing() {
    let mut h = held();
    assert!(!leave(&mut h, LEADER, PROC_A, LEADER));
    assert!(!leave(&mut h, LEADER, PROC_A, T1));
    assert!(leave(&mut h, LEADER, PROC_A, T2));
    open(&mut h, LEADER, PROC_B, u64::MAX, 8);
    join(&mut h, LEADER, PROC_A, T1);
    assert_eq!(h.members[LEADER as usize], vec![LEADER], "no member under the old key");
    assert_eq!(h.ipc.space_of(T1), NO_TABLE, "and it acts on no table");
    assert_eq!(h.ipc.space_of(T2), NO_TABLE, "an ended thread acts on no table");
    join(&mut h, LEADER, PROC_B, T1);
    assert_eq!(h.ipc.space_of(T1), LEADER, "a thread of the new process acts on its table");
}
