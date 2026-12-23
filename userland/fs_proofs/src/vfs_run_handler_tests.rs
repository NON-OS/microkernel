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

use nonos_libc::take_debug_lines;

use super::mkdir::make_after;
use super::run_reclaim_tests::{make, run, with_run1, RUN2, UNKNOWN};
use super::run_start::Reclaim;
use crate::protocol::{EACCES, MKDIR_PARENTS};
use crate::store::StoreError;

/// The reclaim lines said on this thread since the last ask.
fn reclaim_lines() -> Vec<String> {
    let lines = take_debug_lines().into_iter().map(|l| String::from_utf8_lossy(&l).into_owned());
    lines.filter(|l| l.starts_with("[VFS] run reclaim")).collect()
}

#[test]
fn a_root_the_kernel_cannot_answer_starts_no_run_and_makes_nothing() {
    for sender in [0, UNKNOWN] {
        let (mut s, _) = with_run1();
        assert_eq!(make(&mut s, sender, UNKNOWN, &run("2"), &[]), EACCES, "sender {sender}");
        assert!(s.exists(&run("1")) && !s.exists(&run("2")), "sender {sender}");
    }
    let (mut s, _) = with_run1();
    assert_eq!(make(&mut s, 0, 0, &run("2"), &[]), 0, "the kernel holds no root");
    assert!(s.exists(&run("1")) && s.exists(&run("2")), "and so starts no run");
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
