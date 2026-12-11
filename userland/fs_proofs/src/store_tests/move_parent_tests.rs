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

//! A rename or a copy goes only into a directory that is there, as create
//! and mkdir do (rename(2): ENOENT, ENOTDIR), and a positioned write a
//! handle may not make leaves its position where it was.

use super::helpers::{get, put, PID};
use crate::vfs_store::{OpenMode, SeekWhence, Store, StoreError};

#[test]
fn a_rename_into_a_missing_or_file_parent_is_refused_and_moves_nothing() {
    let mut s = Store::new();
    put(&mut s, "/f", b"x");
    assert_eq!(s.rename("/f", "/no/g"), Err(StoreError::NotFound));
    put(&mut s, "/file", b"y");
    assert_eq!(s.rename("/f", "/file/g"), Err(StoreError::NotDir));
    assert_eq!(get(&mut s, "/f"), b"x", "the source stays where it was");
    assert_eq!(s.stat("/no/g"), Err(StoreError::NotFound));
    s.mkdir("/d", PID).unwrap();
    assert_eq!(s.rename("/f", "/d/g"), Ok(()));
    assert_eq!(get(&mut s, "/d/g"), b"x");
}

#[test]
fn a_copy_into_a_missing_or_file_parent_is_refused_and_adds_nothing() {
    let mut s = Store::new();
    put(&mut s, "/f", b"x");
    put(&mut s, "/file", b"y");
    assert_eq!(s.copy("/f", "/no/g", false, PID), Err(StoreError::NotFound));
    assert_eq!(s.copy("/f", "/file/g", false, PID), Err(StoreError::NotDir));
    assert_eq!(s.stat("/no"), Err(StoreError::NotFound), "no parent was made");
    s.mkdir("/d", PID).unwrap();
    assert_eq!(s.copy("/f", "/d/g", false, PID), Ok(1));
}

#[test]
fn a_refused_pwrite_leaves_the_position_and_the_bytes() {
    let mut s = Store::new();
    put(&mut s, "/f", b"abcdef");
    let fd = s.open("/f", PID, OpenMode::READ).unwrap();
    s.seek(fd, PID, SeekWhence::Set, 2).unwrap();
    assert_eq!(s.write_at(fd, PID, 4, b"ZZ"), Err(StoreError::AccessDenied));
    assert_eq!(s.seek(fd, PID, SeekWhence::Cur, 0), Ok(2), "the position moved");
    s.close(fd, PID).unwrap();
    assert_eq!(get(&mut s, "/f"), b"abcdef");
}
