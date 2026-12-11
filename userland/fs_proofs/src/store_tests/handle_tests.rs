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


//! Modes and append, reads and the read cursor.

use super::helpers::{get, put, PID};
use crate::vfs_store::{Store, StoreError};

#[test]
fn chmod_can_re_enable_writes() {
    let mut s = Store::new();
    put(&mut s, "/f", b"a");
    s.chmod("/f", 0o444).unwrap();
    let fd = s.open("/f", PID, false, false, false, false, true).unwrap();
    assert_eq!(s.write(fd, PID, b"x"), Err(StoreError::AccessDenied));
    s.chmod("/f", 0o644).unwrap();
    let fd2 = s.open("/f", PID, false, false, false, false, true).unwrap();
    assert_eq!(s.write(fd2, PID, b"bb"), Ok(2));
}

#[test]
fn append_mode_writes_at_end() {
    let mut s = Store::new();
    put(&mut s, "/f", b"abc");
    let fd = s.open("/f", PID, false, false, false, true, true).unwrap();
    s.write(fd, PID, b"def").unwrap();
    s.close(fd, PID).unwrap();
    assert_eq!(get(&mut s, "/f"), b"abcdef");
}

/// O_APPEND moves writes, not reads: a handle opened to read and append reads the file from
/// the top, then its write lands after the last byte, and a second read goes on from there.
#[test]
fn an_append_handle_reads_from_the_top_and_writes_at_the_end() {
    let mut s = Store::new();
    put(&mut s, "/log", b"one\n");
    let fd = s.open("/log", PID, false, false, false, true, true).unwrap();
    assert_eq!(s.read(fd, PID, 64).unwrap(), b"one\n");
    s.write(fd, PID, b"two\n").unwrap();
    s.close(fd, PID).unwrap();
    let fd = s.open("/log", PID, false, false, false, true, true).unwrap();
    assert_eq!(s.read(fd, PID, 64).unwrap(), b"one\ntwo\n", "the second run sees the first's line");
    s.close(fd, PID).unwrap();
}

#[test]
fn read_respects_max_bytes() {
    let mut s = Store::new();
    put(&mut s, "/f", b"0123456789");
    let fd = s.open("/f", PID, false, false, false, false, true).unwrap();
    assert_eq!(s.read(fd, PID, 4).unwrap(), b"0123");
}

#[test]
fn seek_set_moves_the_read_cursor() {
    use crate::vfs_store::SeekWhence;
    let mut s = Store::new();
    put(&mut s, "/f", b"0123456789");
    let fd = s.open("/f", PID, false, false, false, false, true).unwrap();
    assert_eq!(s.seek(fd, PID, SeekWhence::Set, 4), Ok(4));
    assert_eq!(s.read(fd, PID, 16).unwrap(), b"456789");
}

#[test]
fn a_read_past_the_end_returns_nothing_and_keeps_the_position() {
    // seek lets the position of a handle pass the end (a later write fills the
    // gap); a read from there is at end of file, not a slice out of range:
    // that panicked, ending vfs_pool for every client.
    use crate::vfs_store::SeekWhence;
    let mut s = Store::new();
    put(&mut s, "/f", b"01234567");
    let fd = s.open("/f", PID, false, false, false, false, true).unwrap();
    assert_eq!(s.seek(fd, PID, SeekWhence::Set, 100), Ok(100));
    assert_eq!(s.read(fd, PID, 16).unwrap(), b"");
    assert_eq!(s.seek(fd, PID, SeekWhence::Cur, 0), Ok(100));
    assert_eq!(s.seek(fd, PID, SeekWhence::Set, 8), Ok(8));
    assert_eq!(s.read(fd, PID, 16).unwrap(), b"");
}

#[test]
fn a_position_past_the_largest_file_is_kept_and_only_a_write_there_refused() {
    // lseek past 2 GiB (libc-test regression/lseek-large): a position is a
    // number, as Linux has it; the write that would carry the file past
    // the per-file cap is what the store refuses.
    use crate::vfs_store::SeekWhence;
    let mut s = Store::new();
    put(&mut s, "/f", b"01234567");
    let fd = s.open("/f", PID, false, false, false, false, true).unwrap();
    for pos in [0x7fff_ffffi64, 0x8000_0000, 0xffff_ffff, 0x1_0000_0001, 0x1_ffff_ffff] {
        assert_eq!(s.seek(fd, PID, SeekWhence::Set, pos), Ok(pos as u64));
        assert_eq!(s.seek(fd, PID, SeekWhence::Cur, 0), Ok(pos as u64));
    }
    assert_eq!(s.read(fd, PID, 16).unwrap(), b"");
    assert_eq!(s.write(fd, PID, b"x"), Err(StoreError::Full));
    assert_eq!(s.seek(fd, PID, SeekWhence::Set, i64::MAX), Ok(i64::MAX as u64));
    assert_eq!(s.seek(fd, PID, SeekWhence::Cur, 1), Err(StoreError::Inval));
    assert_eq!(s.seek(fd, PID, SeekWhence::Set, -1), Err(StoreError::Inval));
    assert_eq!(get(&mut s, "/f"), b"01234567");
}

#[test]
fn a_read_after_the_file_shrank_under_the_handle_returns_nothing() {
    // The other way a position passes the end: a truncate by path while a
    // handle is open past the new length. The read once sliced from the old
    // position and aborted vfs (NKA-2026-130).
    let mut s = Store::new();
    put(&mut s, "/f", b"0123456789");
    let fd = s.open("/f", PID, false, false, false, false, true).unwrap();
    assert_eq!(s.read(fd, PID, 8).unwrap(), b"01234567");
    s.truncate("/f", 2).unwrap();
    assert_eq!(s.read(fd, PID, 16).unwrap(), b"");
    s.truncate("/f", 0).unwrap();
    assert_eq!(s.read(fd, PID, 1).unwrap(), b"");
}

#[test]
fn seek_cur_and_end_resolve_against_position_and_length() {
    use crate::vfs_store::SeekWhence;
    let mut s = Store::new();
    put(&mut s, "/f", b"0123456789");
    let fd = s.open("/f", PID, false, false, false, false, true).unwrap();
    s.read(fd, PID, 3).unwrap();
    assert_eq!(s.seek(fd, PID, SeekWhence::Cur, 2), Ok(5));
    assert_eq!(s.seek(fd, PID, SeekWhence::End, -1), Ok(9));
    assert_eq!(s.read(fd, PID, 16).unwrap(), b"9");
    assert_eq!(s.seek(fd, PID, SeekWhence::End, 0), Ok(10));
}
