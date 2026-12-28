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

//! Directories, modes, truncation, copies and removal.

use super::helpers::{get, put, PID};
use crate::vfs_store::{Store, StoreError};

#[test]
fn mkdir_p_creates_missing_ancestors() {
    let mut s = Store::new();
    s.mkdir_all("/a/b/c", 1).unwrap();
    assert!(s.stat("/a").unwrap().1);
    assert!(s.stat("/a/b").unwrap().1);
    assert!(s.stat("/a/b/c").unwrap().1);
}

#[test]
fn mkdir_existing_is_rejected() {
    let mut s = Store::new();
    s.mkdir("/a", 1).unwrap();
    assert_eq!(s.mkdir("/a", 1), Err(StoreError::Exists));
}

#[test]
fn write_then_read_roundtrips() {
    let mut s = Store::new();
    put(&mut s, "/f", b"hello world");
    assert_eq!(get(&mut s, "/f"), b"hello world");
    assert_eq!(s.stat("/f").unwrap().0, 11);
}

#[test]
fn default_modes_are_file_644_dir_755() {
    let mut s = Store::new();
    put(&mut s, "/f", b"");
    s.mkdir("/d", 1).unwrap();
    assert_eq!(s.stat("/f").unwrap().3, 0o644);
    assert_eq!(s.stat("/d").unwrap().3, 0o755);
}

#[test]
fn chmod_readonly_blocks_writes_and_truncate() {
    let mut s = Store::new();
    put(&mut s, "/f", b"hello");
    s.chmod("/f", 0o444).unwrap();
    // A handle on a read-only file carries no write permission.
    let fd = s.open("/f", PID, crate::store::OpenMode::WRITE).unwrap();
    assert_eq!(s.write(fd, PID, b"x"), Err(StoreError::AccessDenied));
    // Opening with O_TRUNC on a read-only file is refused before clearing it.
    assert_eq!(s.open("/f", PID, crate::store::OpenMode::TRUNCATE), Err(StoreError::AccessDenied));
    // The content is untouched.
    assert_eq!(get(&mut s, "/f"), b"hello");
}

#[test]
fn truncate_shrinks_and_zero_grows_without_stale_data() {
    let mut s = Store::new();
    put(&mut s, "/f", b"abcdef");
    s.truncate("/f", 3).unwrap();
    assert_eq!(s.stat("/f").unwrap().0, 3);
    assert_eq!(get(&mut s, "/f"), b"abc");
    // Growing back must zero-fill, never resurrect the dropped "def".
    s.truncate("/f", 6).unwrap();
    assert_eq!(get(&mut s, "/f"), b"abc\0\0\0");
}

#[test]
fn copy_file_duplicates_content() {
    let mut s = Store::new();
    put(&mut s, "/f", b"payload");
    s.copy("/f", "/g", false, 1).unwrap();
    assert_eq!(get(&mut s, "/g"), b"payload");
    // Destination must not already exist.
    assert_eq!(s.copy("/f", "/g", false, 1), Err(StoreError::Exists));
}

#[test]
fn copy_dir_recursive_rewrites_whole_subtree() {
    let mut s = Store::new();
    s.mkdir("/d", 1).unwrap();
    put(&mut s, "/d/x", b"1");
    s.mkdir("/d/sub", 1).unwrap();
    put(&mut s, "/d/sub/y", b"2");
    s.copy("/d", "/d2", true, 1).unwrap();
    assert!(s.stat("/d2").unwrap().1);
    assert_eq!(get(&mut s, "/d2/x"), b"1");
    assert_eq!(get(&mut s, "/d2/sub/y"), b"2");
    // Original is left intact.
    assert_eq!(get(&mut s, "/d/x"), b"1");
}

#[test]
fn rmdir_of_a_file_is_not_a_directory_and_keeps_it() {
    let mut s = Store::new();
    s.mkdir("/d", 1).unwrap();
    put(&mut s, "/d/file.txt", b"FOO\n");
    for recursive in [false, true] {
        assert_eq!(s.rmdir("/d/file.txt", recursive), Err(StoreError::NotDir));
        assert_eq!(get(&mut s, "/d/file.txt"), b"FOO\n");
    }
    s.rmdir("/d", true).unwrap();
    assert_eq!(s.stat("/d/file.txt"), Err(StoreError::NotFound));
}

#[test]
fn rmdir_refuses_nonempty_then_removes_recursively() {
    let mut s = Store::new();
    s.mkdir("/d", 1).unwrap();
    put(&mut s, "/d/x", b"1");
    s.mkdir("/d/sub", 1).unwrap();
    put(&mut s, "/d/sub/y", b"2");
    assert_eq!(s.rmdir("/d", false), Err(StoreError::NotEmpty));
    s.rmdir("/d", true).unwrap();
    assert_eq!(s.stat("/d"), Err(StoreError::NotFound));
    assert_eq!(s.stat("/d/x"), Err(StoreError::NotFound));
    assert_eq!(s.stat("/d/sub/y"), Err(StoreError::NotFound));
}
