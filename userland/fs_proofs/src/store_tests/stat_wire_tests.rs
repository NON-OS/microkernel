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

//! The inode number and permission bits of OP_STAT, and the flags byte of OP_MKDIR,
//! as the real handlers put them on the wire.

use alloc::vec::Vec;

use super::helpers::{put, PID};
use crate::protocol::{decode_request, HDR_LEN, MKDIR_PARENTS, OP_MKDIR, OP_STAT};
use crate::vfs_handlers::{mkdir::mkdir, stat::stat};
use crate::vfs_store::{OpenMode, Store};

fn frame(op: u16, path: &str, tail: &[u8]) -> Vec<u8> {
    let payload = [&PID.to_le_bytes()[..], &[path.len() as u8], path.as_bytes(), tail].concat();
    let mut b = Vec::new();
    b.extend_from_slice(&0x4E4F_5646u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&op.to_le_bytes());
    b.extend_from_slice(&[0; 8]);
    b.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    b.extend_from_slice(&payload);
    b
}

/// Status, inode number and permission bits of a STAT of `path`.
fn stat_of(s: &mut Store, path: &str) -> (i32, u64, u32) {
    let tx = frame(OP_STAT, path, &[]);
    let rx = stat(s, decode_request(&tx).unwrap(), 0);
    let status = i32::from_le_bytes(rx[HDR_LEN..HDR_LEN + 4].try_into().unwrap());
    if status != 0 {
        return (status, 0, 0);
    }
    let body = &rx[HDR_LEN + 4..];
    assert_eq!(body.len(), 48, "size, flags, three times, inode number, mode");
    let ino = u64::from_le_bytes(body[36..44].try_into().unwrap());
    (0, ino, u32::from_le_bytes(body[44..48].try_into().unwrap()))
}

#[test]
fn stat_carries_a_stable_inode_number_and_the_mode() {
    let mut s = Store::new();
    put(&mut s, "/f", b"x");
    let (status, ino, mode) = stat_of(&mut s, "/f");
    assert_eq!((status, mode), (0, 0o644));
    let fd = s.open("/f", PID, OpenMode::READ).unwrap();
    s.close(fd, PID).unwrap();
    assert_eq!(stat_of(&mut s, "/f").1, ino, "the same across stats and opens");
    s.chmod("/f", 0o444).unwrap();
    assert_eq!(stat_of(&mut s, "/f"), (0, ino, 0o444));
}

#[test]
fn a_file_in_a_read_only_tree_shows_no_write_bits() {
    let mut s = Store::new();
    s.install_chunk("/capsules/a.elf", 0, b"elf", 0, true).unwrap();
    assert_eq!(stat_of(&mut s, "/capsules/a.elf").2, 0o444);
}

fn mkdir_status(s: &mut Store, path: &str, tail: &[u8]) -> i32 {
    let tx = frame(OP_MKDIR, path, tail);
    let rx = mkdir(s, decode_request(&tx).unwrap(), 0, || crate::store::CallerRoot::Kernel);
    i32::from_le_bytes(rx[HDR_LEN..HDR_LEN + 4].try_into().unwrap())
}

#[test]
fn mkdir_makes_parents_only_when_the_flag_asks() {
    let mut s = Store::new();
    assert_eq!(mkdir_status(&mut s, "/a/b", &[]), -2, "ENOENT without the flag");
    assert_eq!(mkdir_status(&mut s, "/a/b", &[MKDIR_PARENTS]), 0);
    assert!(s.stat("/a").unwrap().1);
    assert_eq!(mkdir_status(&mut s, "/a/c", &[0x80]), -22, "an unknown flag is EINVAL");
}
