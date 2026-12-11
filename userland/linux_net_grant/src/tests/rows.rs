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

//! A grant lives as long as its family: none while the family changes, the
//! next family under the pid is refused, ended families are reaped, and a
//! full table keeps its rows.

use alloc::vec::Vec;

use nonos_linux_policy::mask::NET_ANON;

use super::{boxed, family, policy, Kernel, PID, PROGRAM};
use crate::{decide, Ask, Grant, Grants, Refusal, MAX_ROWS};

#[test]
fn no_family_or_a_family_that_changes_while_deciding_gets_no_grant() {
    let p = policy(NET_ANON);
    assert_eq!(decide(PID, Ask::Policy(&p), &Kernel::default()), Err(Refusal::NoFamily));
    let k = family(&p);
    k.churn.set(true);
    assert_eq!(decide(PID, Ask::Policy(&p), &k), Err(Refusal::NoFamily));
}

#[test]
fn the_next_family_under_the_same_pid_is_refused_its_first_stream() {
    let p = policy(NET_ANON);
    let k = family(&p);
    let mut grants = Grants::new();
    let (grant, g) = decide(PID, Ask::Policy(&p), &k).unwrap();
    grants.insert(PID, g, grant).unwrap();
    assert!(grants.admits(PID, &k));
    // The family is sealed and the next one reserved under the same pid,
    // running a program granted nothing: no window, no recheck interval.
    k.family(PID, 6, &[]);
    assert!(!grants.may_reach(PID, b"example.com", 443, &k), "its first stream");
    assert!(!grants.admits(PID, &k));
    assert_eq!(grants.pids().count(), 0, "the row went with its family");
}

#[test]
fn a_grant_dies_with_its_family() {
    let k = boxed(b"allow:net:a.example:1");
    let mut grants = Grants::new();
    let (grant, g) = decide(PID, Ask::Box, &k).unwrap();
    grants.insert(PID, g, grant).unwrap();
    k.generation.borrow_mut().remove(&PID);
    assert!(!grants.admits(PID, &k));
}

#[test]
fn reaping_drops_the_rows_of_ended_families_only() {
    let k = Kernel::default();
    k.family(PID, 3, &[]);
    k.family(PID + 1, 4, &[]);
    let mut grants = Grants::new();
    grants.insert(PID, 3, Grant::Policy { program: PROGRAM }).unwrap();
    grants.insert(PID + 1, 2, Grant::Policy { program: PROGRAM }).unwrap();
    grants.reap(&k);
    assert_eq!(grants.pids().collect::<Vec<_>>(), [PID]);
}

#[test]
fn a_full_table_refuses_a_new_grant_and_keeps_its_rows() {
    let mut grants = Grants::new();
    let g = || Grant::Policy { program: PROGRAM };
    for pid in 0..MAX_ROWS as u32 {
        grants.insert(pid, 1, g()).unwrap();
    }
    assert_eq!(grants.insert(9999, 1, g()), Err(Refusal::Full));
    assert_eq!(grants.insert(3, 2, g()), Ok(()), "a row asked again is replaced");
    assert_eq!(grants.pids().count(), MAX_ROWS);
}
