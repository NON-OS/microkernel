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


//! Seeking past the edges, foreign handles and opening exclusively.

use alloc::vec::Vec;

use super::helpers::{get, put, PID};
use crate::vfs_store::{Store, StoreError};

#[test]
fn seek_before_start_is_invalid() {
    use crate::vfs_store::SeekWhence;
    let mut s = Store::new();
    put(&mut s, "/f", b"abc");
    let fd = s.open("/f", PID, false, false, false, false, true).unwrap();
    assert_eq!(s.seek(fd, PID, SeekWhence::Set, -1), Err(StoreError::Inval));
    assert_eq!(s.seek(fd, PID, SeekWhence::End, -4), Err(StoreError::Inval));
}

#[test]
fn seek_past_eof_then_write_zero_fills_the_gap() {
    use crate::vfs_store::SeekWhence;
    let mut s = Store::new();
    put(&mut s, "/f", b"ab");
    let fd = s.open("/f", PID, false, false, false, false, true).unwrap();
    assert_eq!(s.seek(fd, PID, SeekWhence::Set, 4), Ok(4));
    s.write(fd, PID, b"z").unwrap();
    s.close(fd, PID).unwrap();
    assert_eq!(get(&mut s, "/f"), b"ab\0\0z");
}

#[test]
fn seek_on_a_foreign_fd_is_rejected() {
    use crate::vfs_store::SeekWhence;
    let mut s = Store::new();
    put(&mut s, "/f", b"abc");
    let fd = s.open("/f", PID, false, false, false, false, true).unwrap();
    assert_eq!(s.seek(fd, 99, SeekWhence::Set, 0), Err(StoreError::BadFd));
}

/// O_EXCL: of two callers asking for the same new file, the first gets it and the second is told
/// it exists, which is what a lock file needs. The file is created empty and opened writable.
#[test]
fn an_exclusive_open_creates_once_and_then_refuses() {
    let mut s = Store::new();
    let fd = s.open_new("/run.lock", PID, false, true).expect("the first caller creates it");
    s.write(fd, PID, b"held").unwrap();
    assert_eq!(s.open_new("/run.lock", 2, false, true), Err(StoreError::Exists));
    assert_eq!(
        s.open_new("/run.lock", PID, false, true),
        Err(StoreError::Exists),
        "the holder itself cannot take it twice"
    );
    s.close(fd, PID).unwrap();
    assert_eq!(get(&mut s, "/run.lock"), b"held", "a refused open leaves the file as it was");
    s.unlink("/run.lock").unwrap();
    let fd = s.open_new("/run.lock", 2, false, true).expect("free again once removed");
    s.close(fd, 2).unwrap();
}

/// A full handle table refuses an open before any file is created, so a refused exclusive open
/// leaves no empty file that would block the next attempt.
#[test]
fn a_full_handle_table_creates_nothing() {
    let mut s = Store::new();
    put(&mut s, "/f", b"x");
    // Two owners at their share fill the table: each may hold half of it.
    let mut held = Vec::new();
    for owner in [10, 11] {
        for _ in 0..crate::vfs_store::PER_OWNER_FDS {
            held.push((s.open("/f", owner, false, false, false, false, false).unwrap(), owner));
        }
    }
    assert_eq!(s.open_new("/new", PID, false, true), Err(StoreError::Full));
    assert_eq!(s.open("/new2", PID, true, false, false, false, true), Err(StoreError::Full));
    assert_eq!(s.stat("/new").err(), Some(StoreError::NotFound));
    assert_eq!(s.stat("/new2").err(), Some(StoreError::NotFound));
    let (fd, owner) = held.pop().unwrap();
    s.close(fd, owner).unwrap();
    let fd = s.open_new("/new", PID, false, true).expect("a free handle lets it through");
    s.close(fd, PID).unwrap();
}
