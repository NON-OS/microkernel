// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later
//! Declared out of order, as the harness hands them over by name. In name
//! order: a pass, a failed assertion, which ends the process after its
//! record, an ignored test, one that must panic, one that ends the process
//! without a panic, which a resume records as a CRASH, a pass, and a panic
//! on another thread.

#[test]
fn g_fails_on_a_thread() {
    let _ = std::thread::spawn(|| panic!("on a thread")).join();
}

#[test]
fn a_passes() {}

#[test]
fn f_passes() {}

#[test]
fn b_fails() {
    assert_eq!(1 + 1, 3, "one and one");
}

#[test]
fn e_ends() {
    std::process::exit(3);
}

#[test]
#[ignore = "the fixture asks for it"]
fn c_ignored() {}

#[test]
#[should_panic(expected = "asked for")]
fn d_must_panic() {
    panic!("asked for");
}
