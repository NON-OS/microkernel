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

//! A file or directory is made only in a directory that is there, as
//! open(2) and mkdir(2) have it; mkdir -p is asked for by name.

use super::helpers::{put, PID};
use crate::vfs_store::{OpenMode, Store, StoreError};

#[test]
fn a_create_under_a_missing_parent_is_not_found_and_makes_nothing() {
    let mut s = Store::new();
    assert_eq!(s.open("/no/f", PID, OpenMode::CREATE), Err(StoreError::NotFound));
    assert_eq!(s.open_new("/no/f", PID, false, true), Err(StoreError::NotFound));
    assert_eq!(s.stat("/no"), Err(StoreError::NotFound), "no parent was made");
    assert_eq!(s.stat("/no/f"), Err(StoreError::NotFound));
}

#[test]
fn a_create_under_a_file_is_not_a_directory() {
    let mut s = Store::new();
    put(&mut s, "/f", b"x");
    assert_eq!(s.open("/f/g", PID, OpenMode::CREATE), Err(StoreError::NotDir));
    assert_eq!(s.mkdir("/f/d", PID), Err(StoreError::NotDir));
}

#[test]
fn a_create_in_a_directory_that_is_there_succeeds() {
    let mut s = Store::new();
    s.mkdir("/d", PID).unwrap();
    let fd = s.open("/d/f", PID, OpenMode::CREATE).unwrap();
    s.close(fd, PID).unwrap();
    assert!(!s.stat("/d/f").unwrap().1);
}

/// A tree an earlier store kept without its directory entries reads as
/// directories in a listing, so a create beside its files is allowed.
#[test]
fn a_directory_shown_only_by_what_is_beneath_it_takes_a_create() {
    let mut s = Store::new();
    s.install_chunk("/images/pepe.png", 0, b"png", 0, true).unwrap();
    assert_eq!(s.stat("/images"), Err(StoreError::NotFound), "no entry of its own");
    let fd = s.open("/images/new.png", PID, OpenMode::CREATE).unwrap();
    s.close(fd, PID).unwrap();
    assert_eq!(s.open("/imag/new.png", PID, OpenMode::CREATE), Err(StoreError::NotFound));
}

#[test]
fn mkdir_under_a_missing_parent_is_not_found() {
    let mut s = Store::new();
    assert_eq!(s.mkdir("/a/b", PID), Err(StoreError::NotFound));
    assert_eq!(s.stat("/a"), Err(StoreError::NotFound), "no parent was made");
    s.mkdir("/a", PID).unwrap();
    s.mkdir("/a/b", PID).unwrap();
}

#[test]
fn mkdir_all_makes_the_parents_and_takes_a_tree_already_there() {
    let mut s = Store::new();
    s.mkdir_all("/a/b/c", PID).unwrap();
    s.mkdir_all("/a/b/c", PID).expect("a directory already there is no error");
    s.mkdir_all("/a/b/d", PID).unwrap();
    assert!(s.stat("/a/b/d").unwrap().1);
    put(&mut s, "/a/f", b"x");
    assert_eq!(s.mkdir_all("/a/f/g", PID), Err(StoreError::NotDir));
    assert_eq!(s.stat("/a/f/g"), Err(StoreError::NotFound));
}
