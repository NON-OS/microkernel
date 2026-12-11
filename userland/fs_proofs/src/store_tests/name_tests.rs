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


//! Handles across unlink, stat, usage, writes in sequence and mtime.

use alloc::vec;

use super::helpers::{get, put, PID};
use crate::vfs_store::Store;

#[test]
fn unlink_reindexes_open_handles_to_the_right_file() {
    let mut s = Store::new();
    put(&mut s, "/a", b"aaa");
    put(&mut s, "/z", b"zzz");
    // Hold a handle on /z, then delete an earlier file; the handle must still
    // read /z, proving the fd file-index shift is correct.
    let fd = s.open("/z", PID, false, false, false, false, true).unwrap();
    s.unlink("/a").unwrap();
    assert_eq!(s.read(fd, PID, 1 << 20).unwrap(), b"zzz");
}

#[test]
fn directory_stat_reports_immediate_child_count() {
    let mut s = Store::new();
    s.mkdir("/c", 1).unwrap();
    put(&mut s, "/c/a", b"");
    put(&mut s, "/c/b", b"");
    s.mkdir("/c/sub", 1).unwrap();
    put(&mut s, "/c/sub/deep", b""); // not an immediate child of /c
    assert_eq!(s.stat("/c").unwrap().0, 3);
}

#[test]
fn usage_tracks_files_and_bytes() {
    let mut s = Store::new();
    assert_eq!(s.usage().0, 0);
    put(&mut s, "/f", b"hello");
    put(&mut s, "/g", b"world!");
    let (files, bytes, max) = s.usage();
    assert_eq!(files, 2);
    assert_eq!(bytes, 11);
    assert!(max >= 2048);
}

#[test]
fn sequential_writes_advance_position() {
    // The mechanism chunked client writes rely on: successive writes to one
    // handle append across the file rather than overwriting.
    let mut s = Store::new();
    let fd = s.open("/big", PID, true, false, true, false, true).unwrap();
    s.write(fd, PID, &[b'x'; 100]).unwrap();
    s.write(fd, PID, &[b'y'; 50]).unwrap();
    s.close(fd, PID).unwrap();
    assert_eq!(s.stat("/big").unwrap().0, 150);
    let data = get(&mut s, "/big");
    assert_eq!(&data[..100], &vec![b'x'; 100][..]);
    assert_eq!(&data[100..], &vec![b'y'; 50][..]);
}

#[test]
fn write_refreshes_mtime() {
    let mut s = Store::new();
    put(&mut s, "/f", b"a");
    let first = s.stat("/f").unwrap().2;
    put(&mut s, "/f", b"bb");
    let second = s.stat("/f").unwrap().2;
    assert!(second > first, "mtime should advance on write");
}
