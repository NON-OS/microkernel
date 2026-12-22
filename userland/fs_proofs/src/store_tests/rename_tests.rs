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

//! Renames: of a file, replacing a file, keeping directories, and of a subtree.

use super::helpers::{get, put, PID};
use crate::vfs_store::{Store, StoreError};

#[test]
fn rename_moves_a_file_and_replaces_an_existing_file_as_rename_2_does() {
    let mut s = Store::new();
    put(&mut s, "/a", b"data");
    s.rename("/a", "/b").unwrap();
    assert_eq!(s.stat("/a"), Err(StoreError::NotFound));
    assert_eq!(get(&mut s, "/b"), b"data");
    // A file renamed onto a file replaces it in the same step (rename_rule.rs).
    put(&mut s, "/c", b"x");
    s.rename("/b", "/c").unwrap();
    assert_eq!(s.stat("/b"), Err(StoreError::NotFound));
    assert_eq!(get(&mut s, "/c"), b"data");
}

/// The rename of POSIX: a file moved onto an existing file takes its place, which is how a program
/// swaps in a new version it wrote beside the old one.
#[test]
fn a_replacing_rename_swaps_a_file_in_place() {
    let mut s = Store::new();
    put(&mut s, "/anchor", b"1 old");
    put(&mut s, "/anchor.tmp", b"2 new");
    s.rename_replacing("/anchor.tmp", "/anchor").unwrap();
    assert_eq!(s.stat("/anchor.tmp"), Err(StoreError::NotFound));
    assert_eq!(get(&mut s, "/anchor"), b"2 new");
    // Onto a name that is free it is a plain rename, and onto itself nothing.
    s.rename_replacing("/anchor", "/moved").unwrap();
    assert_eq!(get(&mut s, "/moved"), b"2 new");
    s.rename_replacing("/moved", "/moved").unwrap();
    assert_eq!(get(&mut s, "/moved"), b"2 new");
}

/// A replacing rename, the one std asks for, answers for directories as rename(2) does, so
/// std::fs::rename callers match DirectoryNotEmpty, IsADirectory and NotADirectory; a handle to
/// another file is not disturbed by the entry the rename removed.
#[test]
fn a_replacing_rename_answers_for_directories_as_rename_2_does() {
    let mut s = Store::new();
    s.mkdir("/d", 1).unwrap();
    put(&mut s, "/d/x", b"1");
    s.mkdir("/full", 1).unwrap();
    put(&mut s, "/full/y", b"2");
    put(&mut s, "/f", b"f");
    assert_eq!(s.rename_replacing("/d", "/full"), Err(StoreError::NotEmpty));
    assert_eq!(s.rename_replacing("/f", "/d"), Err(StoreError::IsDir));
    assert_eq!(s.rename_replacing("/d", "/f"), Err(StoreError::NotDir));
    assert_eq!((get(&mut s, "/d/x"), get(&mut s, "/full/y")), (b"1".to_vec(), b"2".to_vec()));
    // An empty directory is replaced by a directory in one step, as rename(2) replaces it.
    s.mkdir("/empty", 1).unwrap();
    s.rename_replacing("/d", "/empty").unwrap();
    assert_eq!((s.stat("/d"), get(&mut s, "/empty/x")), (Err(StoreError::NotFound), b"1".to_vec()));
    put(&mut s, "/a", b"aaa");
    put(&mut s, "/b", b"bbb");
    put(&mut s, "/z", b"zzz");
    let fd = s.open("/z", PID, crate::store::OpenMode::WRITE).unwrap();
    s.rename_replacing("/a", "/b").unwrap();
    assert_eq!(s.read(fd, PID, 16).unwrap(), b"zzz", "the handle still names its own file");
    assert_eq!(s.rename_replacing("/missing", "/b"), Err(StoreError::NotFound));
}

#[test]
fn rename_rewrites_a_directory_subtree() {
    let mut s = Store::new();
    s.mkdir("/d", 1).unwrap();
    put(&mut s, "/d/x", b"1");
    s.mkdir("/d/sub", 1).unwrap();
    put(&mut s, "/d/sub/y", b"2");
    s.rename("/d", "/e").unwrap();
    assert_eq!(s.stat("/d"), Err(StoreError::NotFound));
    assert!(s.stat("/e").unwrap().1);
    assert_eq!(get(&mut s, "/e/x"), b"1");
    assert_eq!(get(&mut s, "/e/sub/y"), b"2");
}
