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

//! The inode number of a file holds for its life, and its write bits are kept
//! by chmod and enforced at an open for writing and a truncate by path.

use super::helpers::{get, put, PID};
use crate::vfs_store::{OpenMode, Store, StoreError};

#[test]
fn the_inode_number_is_the_same_across_stats_opens_and_a_rename() {
    let mut s = Store::new();
    put(&mut s, "/a", b"1");
    put(&mut s, "/b", b"2");
    let a = s.ino("/a").unwrap();
    assert_eq!(s.ino("/a"), Ok(a), "a second stat");
    let fd = s.open("/a", PID, OpenMode::WRITE).unwrap();
    s.write(fd, PID, b"more").unwrap();
    s.close(fd, PID).unwrap();
    assert_eq!(s.ino("/a"), Ok(a), "after an open and a write");
    assert_ne!(s.ino("/b"), Ok(a), "another file");
    s.unlink("/b").unwrap();
    assert_eq!(s.ino("/a"), Ok(a), "an earlier entry removed moves no number");
    s.rename("/a", "/c").unwrap();
    assert_eq!(s.ino("/c"), Ok(a), "a rename keeps the file");
    s.copy("/c", "/d", false, PID).unwrap();
    assert_ne!(s.ino("/d"), Ok(a), "a copy is a file of its own");
    assert_eq!(s.ino("/"), Ok(1));
    assert_eq!(s.ino("/gone"), Err(StoreError::NotFound));
}

#[test]
fn an_open_that_demands_a_write_of_a_read_only_file_is_refused() {
    let mut s = Store::new();
    put(&mut s, "/f", b"keep");
    s.chmod("/f", 0o444).unwrap();
    assert_eq!(s.stat("/f").unwrap().3, 0o444, "chmod is kept");
    assert_eq!(s.open("/f", PID, OpenMode::WRITE.demanding()), Err(StoreError::AccessDenied));
    assert_eq!(s.open("/f", PID, OpenMode::TRUNCATE), Err(StoreError::AccessDenied));
    assert_eq!(s.truncate("/f", 0), Err(StoreError::AccessDenied));
    // An open that does not say it writes gets a handle that cannot.
    let fd = s.open("/f", PID, OpenMode::WRITE).unwrap();
    assert_eq!(s.write(fd, PID, b"x"), Err(StoreError::AccessDenied));
    assert_eq!(s.write_at(fd, PID, 0, b"x"), Err(StoreError::AccessDenied));
    s.close(fd, PID).unwrap();
    assert_eq!(get(&mut s, "/f"), b"keep");
}

#[test]
fn chmod_back_to_writable_lets_the_write_through() {
    let mut s = Store::new();
    put(&mut s, "/f", b"old");
    s.chmod("/f", 0o444).unwrap();
    s.chmod("/f", 0o644).unwrap();
    let fd = s.open("/f", PID, OpenMode::REPLACE.demanding()).unwrap();
    s.write(fd, PID, b"new").unwrap();
    s.close(fd, PID).unwrap();
    assert_eq!(get(&mut s, "/f"), b"new");
    assert_eq!(s.chmod("/gone", 0o644), Err(StoreError::NotFound));
}

#[test]
fn a_new_file_made_by_a_demanding_open_is_writable() {
    let mut s = Store::new();
    let fd = s.open("/n", PID, OpenMode::CREATE_NEW.demanding()).unwrap();
    assert_eq!(s.write(fd, PID, b"ok"), Ok(2));
}
