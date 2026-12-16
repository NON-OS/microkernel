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

//! Threads and the process key (core::life::run): every thread of a process
//! acts on the one table of the process; a thread ending leaves it open; and a
//! thread that outlives its leader reaches no table once the pid is reused
//! (the system call answers ESRCH, not another process table).

use super::core_rule::life::{close, open, run, Held};
use super::core_rule::waits::Refused;
use super::core_rule::{Call, Cap, CapError, KIND_ENDPOINT};

/// The pid of the leader, the key its process and threads share, the tid of a thread,
/// and the key of a later process given the same pid.
const LEADER: u32 = 4;
const PROC_A: usize = 0xA000;
const THREAD: u32 = 9;
const PROC_B: usize = 0xB000;

fn held() -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, LEADER, PROC_A, u64::MAX, 8);
    h.tables[LEADER as usize].slots[1] = Some(Cap {
        object: 1,
        kind: KIND_ENDPOINT,
        class: 2,
        rights: 0xF,
        badge: 0,
        parent: None,
        born: 0,
    });
    h
}

#[test]
fn a_thread_acts_on_its_processes_one_table() {
    let mut h = held();
    // The system call resolves a thread to (the leader pid of its group, its process key).
    assert_eq!(run(&mut h, LEADER, PROC_A, Call::Copy { src: 1, dst: 2, rights: 1 }), Ok(()));
    assert!(h.tables[LEADER as usize].slots[2].is_some());
    assert!(h.tables.get(THREAD as usize).is_none_or(|t| !t.live), "no table of the thread's own");
}

#[test]
fn a_thread_ending_leaves_its_processes_table_open() {
    let mut h = held();
    close(&mut h, THREAD, PROC_A);
    assert!(h.owned(LEADER, PROC_A));
    assert_eq!(run(&mut h, LEADER, PROC_A, Call::Delete { slot: 1 }), Ok(()));
}

#[test]
fn a_thread_outliving_its_leader_reaches_no_table_after_the_pid_is_reused() {
    let mut h = held();
    close(&mut h, LEADER, PROC_A);
    assert_eq!(
        run(&mut h, LEADER, PROC_A, Call::Delete { slot: 1 }),
        Err(Refused::Cap(CapError::NoCaller))
    );
    open(&mut h, LEADER, PROC_B, u64::MAX, 8);
    h.tables[LEADER as usize].slots[3] = Some(Cap {
        object: 2,
        kind: KIND_ENDPOINT,
        class: 2,
        rights: 0xF,
        badge: 0,
        parent: None,
        born: 0,
    });
    assert_eq!(
        run(&mut h, LEADER, PROC_A, Call::Delete { slot: 3 }),
        Err(Refused::Cap(CapError::NoCaller)),
        "the old thread"
    );
    assert!(h.tables[LEADER as usize].slots[3].is_some(), "the new process keeps its capability");
    close(&mut h, LEADER, PROC_A);
    assert!(h.owned(LEADER, PROC_B), "a stale close does not close the new table");
    assert_eq!(run(&mut h, LEADER, PROC_B, Call::Delete { slot: 3 }), Ok(()));
}
