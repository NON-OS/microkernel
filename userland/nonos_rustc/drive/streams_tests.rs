// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The streams of the process on files for one call and put back after
//! it (streams.rs). Run with --test-threads=1: fds 0, 1 and 2 belong to
//! the whole process.

use std::io::{Read, Write};
use std::path::PathBuf;

use super::*;

unsafe extern "C" {
    fn close(fd: c_int) -> c_int;
}

fn calls(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("streams-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a directory for the calls");
    dir
}

/// What fds 0, 1 and 2 name, as the kernel of the build machine shows it.
fn named() -> Vec<PathBuf> {
    (0..3)
        .map(|fd| std::fs::read_link(format!("/proc/self/fd/{fd}")).expect("an open fd"))
        .collect()
}

#[test]
fn a_call_writes_its_streams_to_files_and_reads_an_empty_stdin() {
    let dir = calls("write");
    let (read, written) = captured(&dir, || {
        io::stdout().lock().write_all(b"to stdout\n").expect("stdout");
        io::stderr().lock().write_all(b"to stderr\n").expect("stderr");
        let mut input = String::new();
        io::stdin().lock().read_to_string(&mut input).expect("stdin");
        input
    })
    .expect("the call ran");
    assert_eq!(read, "");
    assert_eq!(written.stdout, b"to stdout\n");
    assert_eq!(written.stderr, b"to stderr\n");
    std::fs::remove_dir_all(dir).expect("the calls removed");
}

#[test]
fn the_streams_are_put_back_and_the_files_removed() {
    let dir = calls("back");
    let before = named();
    for _ in 0..2 {
        let (inside, _) = captured(&dir, named).expect("the call ran");
        assert_ne!(inside, before);
        assert_eq!(named(), before);
    }
    assert_eq!(std::fs::read_dir(&dir).expect("the calls").count(), 0);
    std::fs::remove_dir_all(dir).expect("the calls removed");
}

#[test]
fn bytes_left_in_the_buffer_of_stdout_go_to_its_file() {
    let dir = calls("buffer");
    let ((), written) = captured(&dir, || {
        io::stdout().lock().write_all(b"no line end").expect("stdout");
    })
    .expect("the call ran");
    assert_eq!(written.stdout, b"no line end");
    std::fs::remove_dir_all(dir).expect("the calls removed");
}

#[test]
fn no_directory_for_the_calls_moves_no_stream() {
    let before = named();
    let missing = std::env::temp_dir().join(format!("streams-{}-missing/none", std::process::id()));
    let mut ran = false;
    assert!(captured(&missing, || ran = true).is_err());
    assert!(!ran);
    assert_eq!(named(), before);
}

#[test]
fn a_closed_stream_is_refused_and_the_call_not_made() {
    let dir = calls("closed");
    let keep = io::stdin().as_fd().try_clone_to_owned().expect("fd 0");
    // SAFETY: fd 0 is closed for this test alone, which runs on one
    // thread, and `keep` puts it back below.
    assert_eq!(unsafe { close(0) }, 0);
    let mut ran = false;
    let refused = captured(&dir, || ran = true);
    onto(&keep, 0).expect("fd 0 put back");
    assert!(refused.is_err());
    assert!(!ran);
    std::fs::remove_dir_all(dir).expect("the calls removed");
}

#[test]
fn a_stream_closed_at_start_is_found() {
    assert!(standard_open().is_ok());
    let keep = io::stdout().as_fd().try_clone_to_owned().expect("fd 1");
    // SAFETY: fd 1 is closed for this test alone, which runs on one
    // thread, and `keep` puts it back below.
    assert_eq!(unsafe { close(1) }, 0);
    let found = standard_open();
    onto(&keep, 1).expect("fd 1 put back");
    assert!(found.is_err());
}

#[test]
fn stdout_of_the_cap_is_kept_and_one_byte_more_fails_the_call() {
    assert_eq!(KEPT, 16 * 1024 * 1024);
    let dir = calls("cap");
    let full = vec![b'x'; usize::try_from(KEPT).expect("the cap fits")];
    let at = captured(&dir, || io::stdout().lock().write_all(&full).expect("stdout"));
    assert_eq!(at.expect("the call ran").1.stdout.len(), full.len());
    let over = captured(&dir, || {
        io::stdout().lock().write_all(&full).expect("stdout");
        io::stdout().lock().write_all(b"x").expect("stdout");
    });
    assert_eq!(over.err().map(|e| e.kind()), Some(io::ErrorKind::FileTooLarge));
    assert_eq!(std::fs::read_dir(&dir).expect("the calls").count(), 0);
    std::fs::remove_dir_all(dir).expect("the calls removed");
}
