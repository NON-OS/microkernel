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

//! OP_PREAD and OP_PWRITE: each reads or writes at its offset and leaves the
//! handle position where it was, in the store and over the wire.

use alloc::vec::Vec;

use super::helpers::{get, put, PID};
use crate::protocol::{decode_request, HDR_LEN, OP_PREAD, OP_PWRITE, OP_READ};
use crate::vfs_handlers::positioned::{pread, pwrite};
use crate::vfs_handlers::read::read;
use crate::vfs_store::{OpenMode, SeekWhence, Store, StoreError};

fn pos(s: &mut Store, fd: u32) -> u64 {
    s.seek(fd, PID, SeekWhence::Cur, 0).unwrap()
}

#[test]
fn read_at_reads_at_the_offset_and_keeps_the_position() {
    let mut s = Store::new();
    put(&mut s, "/f", b"0123456789");
    let fd = s.open("/f", PID, OpenMode::READ).unwrap();
    s.seek(fd, PID, SeekWhence::Set, 2).unwrap();
    assert_eq!(s.read_at(fd, PID, 6, 3).unwrap(), b"678");
    assert_eq!(pos(&mut s, fd), 2);
    assert_eq!(s.read_at(fd, PID, 20, 3).unwrap(), b"", "past the end reads nothing");
    assert_eq!(pos(&mut s, fd), 2);
    assert_eq!(s.read(fd, PID, 2).unwrap(), b"23", "a plain read goes on from where it was");
}

#[test]
fn write_at_writes_at_the_offset_and_keeps_the_position() {
    let mut s = Store::new();
    put(&mut s, "/f", b"abcdef");
    let fd = s.open("/f", PID, OpenMode::WRITE).unwrap();
    s.seek(fd, PID, SeekWhence::Set, 1).unwrap();
    assert_eq!(s.write_at(fd, PID, 3, b"XY"), Ok(2));
    assert_eq!(pos(&mut s, fd), 1);
    assert_eq!(s.write_at(fd, PID, 8, b"Z"), Ok(1));
    assert_eq!(pos(&mut s, fd), 1);
    s.close(fd, PID).unwrap();
    assert_eq!(get(&mut s, "/f"), b"abcXYf\0\0Z", "a gap past the end is zero-filled");
}

#[test]
fn a_refused_positioned_op_moves_nothing() {
    let mut s = Store::new();
    put(&mut s, "/f", b"abc");
    let fd = s.open("/f", PID, OpenMode::READ).unwrap();
    s.seek(fd, PID, SeekWhence::Set, 1).unwrap();
    assert_eq!(s.write_at(fd, PID, 0, b"x"), Err(StoreError::AccessDenied));
    assert_eq!(pos(&mut s, fd), 1);
    assert_eq!(s.read_at(fd, PID, u64::MAX, 1), Err(StoreError::Inval));
    assert_eq!(pos(&mut s, fd), 1);
    assert_eq!(s.read_at(fd, 99, 0, 1), Err(StoreError::BadFd), "another owner's handle");
}

fn frame(op: u16, payload: &[u8]) -> Vec<u8> {
    let mut b = Vec::new();
    b.extend_from_slice(&0x4E4F_5646u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&op.to_le_bytes());
    b.extend_from_slice(&[0; 8]);
    b.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    b.extend_from_slice(payload);
    b
}

fn words(fd: u32, mid: &[u8], at: u64, tail: &[u8]) -> Vec<u8> {
    [&PID.to_le_bytes()[..], &fd.to_le_bytes(), mid, &at.to_le_bytes(), tail].concat()
}

#[test]
fn the_wire_forms_read_and_write_at_the_offset_and_keep_the_position() {
    let mut s = Store::new();
    put(&mut s, "/f", b"abcdef");
    let fd = s.open("/f", PID, OpenMode::WRITE).unwrap();
    s.seek(fd, PID, SeekWhence::Set, 5).unwrap();
    let tx = frame(OP_PWRITE, &words(fd, &[], 1, b"QR"));
    let rx = pwrite(&mut s, decode_request(&tx).unwrap(), 0);
    assert_eq!(rx[HDR_LEN..], [0, 0, 0, 0, 2, 0, 0, 0], "status 0, two bytes written");
    assert_eq!(pos(&mut s, fd), 5);
    let tx = frame(OP_PREAD, &words(fd, &4u32.to_le_bytes(), 0, &[]));
    let rx = pread(&mut s, decode_request(&tx).unwrap(), 0);
    assert_eq!(rx[HDR_LEN..], *b"\0\0\0\0aQRd");
    assert_eq!(pos(&mut s, fd), 5);
    let short = frame(OP_PREAD, &words(fd, &[], 0, &[]));
    let rx = pread(&mut s, decode_request(&short).unwrap(), 0);
    assert_ne!(rx[HDR_LEN..HDR_LEN + 4], [0; 4], "a payload without max_bytes is refused");
}

/// The OP_READ offset form, the same payload, moves the position: what a
/// pread built on it would get wrong.
#[test]
fn the_read_offset_form_moves_the_position_where_pread_does_not() {
    let mut s = Store::new();
    put(&mut s, "/f", b"abcdef");
    let fd = s.open("/f", PID, OpenMode::READ).unwrap();
    let tx = frame(OP_READ, &words(fd, &2u32.to_le_bytes(), 3, &[]));
    let rx = read(&mut s, decode_request(&tx).unwrap(), 0);
    assert_eq!(rx[HDR_LEN..], *b"\0\0\0\0de");
    assert_eq!(pos(&mut s, fd), 5);
}
