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

//! The reclaim as the mkdir handler runs it (ADR 0006, the reclaim page):
//! the root is that of the pid the request acts for, the handler prints one
//! line when a run goes and none otherwise, a create with parents removes
//! nothing, and a failed removal makes nothing.

use std::cell::Cell;

use nonos_libc::take_debug_lines;

use super::mkdir::make_after;
use super::reach::caller_root_with;
use super::run_reclaim_tests::{make, root_of, run, with_run1, RUN2};
use super::run_start::Reclaim;
use crate::protocol::MKDIR_PARENTS;
use crate::store::StoreError;

/// The reclaim lines said on this thread since the last ask.
fn reclaim_lines() -> Vec<String> {
    let lines = take_debug_lines().into_iter().map(|l| String::from_utf8_lossy(&l).into_owned());
    lines.filter(|l| l.starts_with("[VFS] run reclaim")).collect()
}

#[test]
fn the_root_asked_is_that_of_the_pid_the_request_acts_for() {
    let asked = Cell::new(None);
    let ask = |pid| {
        asked.set(Some(pid));
        root_of(pid)
    };
    assert_eq!(caller_root_with(&RUN2.to_le_bytes(), 0, ask), Some(run("2")), "sender 0");
    assert_eq!(asked.replace(None), Some(RUN2));
    assert_eq!(caller_root_with(&103u32.to_le_bytes(), RUN2, ask), Some(run("2")), "own root");
    assert_eq!(asked.replace(None), Some(RUN2));
    assert_eq!(caller_root_with(&[], RUN2, ask), Some(run("2")), "no pid named");
    assert_eq!(asked.replace(None), Some(RUN2));
    for payload in [&[][..], &0u32.to_le_bytes()[..]] {
        assert_eq!(caller_root_with(payload, 0, ask), None, "pid 0 has no root");
    }
    assert_eq!(asked.get(), None, "pid 0 is never asked");
}

#[test]
fn the_handler_prints_one_line_when_a_run_goes_and_none_otherwise() {
    let (mut s, _) = with_run1();
    reclaim_lines();
    assert_eq!(make(&mut s, 0, RUN2, &run("2"), &[]), 0);
    assert_eq!(reclaim_lines(), ["[VFS] run reclaim /tmp/cc 1"]);
    assert_eq!(make(&mut s, RUN2, RUN2, &format!("{}/out", run("2")), &[]), 0);
    assert_eq!(make(&mut s, 104, 104, &run("4"), &[MKDIR_PARENTS]), 0);
    assert_eq!(reclaim_lines(), Vec::<String>::new(), "nothing went");
    s.rmdir(&run("2"), true).expect("run 2 gone");
    assert_eq!(make(&mut s, 101, 101, &run("1"), &[]), 0, "no lower run");
    assert_eq!(reclaim_lines(), Vec::<String>::new(), "no run went");
}

#[test]
fn a_create_with_parents_removes_nothing() {
    let (mut s, _) = with_run1();
    assert_eq!(make(&mut s, 103, 103, &run("3"), &[MKDIR_PARENTS]), 0);
    assert!(s.exists(&run("1")) && s.exists(&format!("{}/out", run("1"))), "run 1 kept");
}

#[test]
fn a_failed_removal_makes_nothing() {
    let (mut s, _) = with_run1();
    let gone = Reclaim { tree: "/tmp/cc", runs: vec![run("1"), run("0")] };
    assert_eq!(make_after(&mut s, &run("2"), RUN2, Some(&gone)), Err(StoreError::NotFound));
    assert!(!s.exists(&run("2")), "nothing made");
    assert!(!s.exists(&run("1")), "a run removed before the failure stays removed");
    assert_eq!(reclaim_lines(), Vec::<String>::new(), "no line for a failed reclaim");
    assert_eq!(make_after(&mut s, &run("2"), RUN2, None), Ok(()));
    assert!(s.exists(&run("2")), "made with nothing to remove");
}
