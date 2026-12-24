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

//! A run name counts only when it is exactly what `run_root` of the kernel
//! writes (src/security/local_build/tool_trees.rs), so a name a tool chose
//! for itself is never taken for an ended run; a run the store holds only as
//! an implicit directory is taken; and dispatch.rs hands the handler the
//! root the kernel answers for the caller (vfs_run_handler_tests.rs proves
//! the pure part of that root). Run 0 is a run, and a run held only as an
//! implicit directory is never named by its own create.

use super::run_reclaim_tests::{make, run, with_run1, RUN2, W};
use super::run_start::{run_name, run_start};
use crate::files_fixture::put;
use crate::store::Store;

const KERNEL: &str = include_str!("../../../src/security/local_build/tool_trees.rs");
const DISPATCH: &str = include_str!("../../capsule_vfs/src/server/dispatch.rs");
const ASK: &str = include_str!("../../capsule_vfs/src/server/fs_gate/root_ask.rs");

#[test]
fn a_run_name_round_trips_through_the_format_of_the_kernel() {
    assert!(KERNEL.contains("alloc::format!(\"{tree}/{boot:016x}.{n}\")"), "the format moved");
    assert_eq!(run_name(&format!("{W}.0")), Some((0xaa, 0)));
    assert_eq!(run_name(&format!("{W}.1")), Some((0xaa, 1)));
    assert_eq!(run_name("ffffffffffffffff.18446744073709551615"), Some((u64::MAX, u64::MAX)));
    for bad in [
        format!("{W}.01"),
        format!("{W}.00"),
        format!("{W}.+1"),
        format!("{W}.-1"),
        format!("{W}.18446744073709551616"),
        format!("{W}."),
        format!("{W}.1.2"),
        "00000000000000AA.1".into(),
        "+0000000000000aa.1".into(),
        "0000000000000aa.1".into(),
        "000000000000000aa.1".into(),
        "10000000000000000.1".into(),
        "x.3".into(),
        W.into(),
    ] {
        assert_eq!(run_name(&bad), None, "{bad}");
    }
}

#[test]
fn only_a_run_of_the_same_word_and_a_lower_number_is_named() {
    let names = [
        format!("{W}.01"),
        "00000000000000AA.1".into(),
        format!("{W}.18446744073709551616"),
        "00000000000000bb.1".into(),
        format!("{W}.5"),
        format!("{W}.1/deep"),
        "not-a-run".into(),
    ];
    let mut s = Store::new();
    s.mkdir_all("/tmp/cc", RUN2).expect("tree");
    for n in &names {
        s.install_chunk(&format!("/tmp/cc/{n}/f"), 0, b"f", RUN2, true).expect("implicit");
    }
    let found = run_start(&run("2"), false, s.names(), || Some(run("2")));
    let found = found.expect("a run start");
    assert_eq!(found.runs, [run("1")], "the implicit run 1 alone");
    assert_eq!(make(&mut s, RUN2, RUN2, &run("2"), &[]), 0);
    assert!(!s.names().any(|n| n.starts_with(&format!("{}/", run("1")))), "run 1 taken whole");
    for n in &names[..5] {
        assert!(s.exists(&format!("/tmp/cc/{n}/f")), "{n} kept");
    }
    for other in ["/tmp/cc/00000000000000bb.3", "/tmp/cc/x.3", "/tmp/ccx/00000000000000aa.3"] {
        let (s, _) = with_run1();
        let found = run_start(other, false, s.names(), || Some(other.into()));
        assert!(found.map_or(true, |r| r.runs.is_empty()), "{other} names no run");
    }
    let (s, _) = with_run1();
    assert_eq!(run_start(&run("2"), true, s.names(), || Some(run("2"))), None, "already there");
}

#[test]
fn the_create_of_run_1_removes_run_0() {
    let mut s = Store::new();
    s.mkdir_all(&run("0"), 100).expect("run 0");
    put(&mut s, &format!("{}/out", run("0")), b"0");
    assert_eq!(make(&mut s, 101, 101, &run("1"), &[]), 0);
    assert!(!s.exists(&run("0")) && !s.exists(&format!("{}/out", run("0"))), "run 0 taken");
    assert!(s.exists(&run("1")), "run 1 made");
}

#[test]
fn the_create_of_an_implicit_run_keeps_its_own_files() {
    let mut s = Store::new();
    s.mkdir_all("/tmp/cc", RUN2).expect("tree");
    s.install_chunk(&format!("{}/f", run("2")), 0, b"f", RUN2, true).expect("implicit");
    assert!(!s.exists(&run("2")), "run 2 only an implicit directory");
    assert_eq!(make(&mut s, RUN2, RUN2, &run("2"), &[]), 0);
    assert!(s.exists(&format!("{}/f", run("2"))), "f kept: run 2 never names itself");
}

#[test]
fn dispatch_hands_mkdir_the_root_of_the_caller() {
    assert!(DISPATCH.contains("let ask = || super::fs_gate::request_root(payload, sender_pid);"));
    assert!(DISPATCH
        .contains("OP_MKDIR => handlers::mkdir(store, req, sender_pid, || root.get().clone()),"));
    assert!(ASK.contains("super::caller_root::caller_root(payload, sender_pid, kernel_root)"));
}
