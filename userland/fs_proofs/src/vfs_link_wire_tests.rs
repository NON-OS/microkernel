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

//! OP_SYMLINK and OP_READLINK over the wire, the stat of a link a request
//! asks not to follow, the link pass of dispatch and the gate tables.

use super::link_walk::refusal;
use super::links::{readlink, symlink};
use crate::files_fixture::PID;
use crate::protocol::{
    Request, EACCES, EEXIST, ELOOP, EPERM, HDR_LEN, OP_COPY, OP_LIST, OP_MKDIR, OP_OPEN,
    OP_READLINK, OP_RENAME, OP_STAT, OP_SYMLINK, OP_UNLINK, REQ_NOFOLLOW,
};
use crate::server::stat::stat;
use crate::store::Store;

fn pair(text: &str) -> Vec<u8> {
    [&[u8::try_from(text.len()).expect("a short path")][..], text.as_bytes()].concat()
}

fn status(rx: &[u8]) -> i32 {
    i32::from_le_bytes(rx[HDR_LEN..HDR_LEN + 4].try_into().expect("a status"))
}

fn send(s: &mut Store, op: u16, flags: u16, pid: u32, parts: &[&str]) -> Vec<u8> {
    let tail: Vec<u8> = parts.iter().flat_map(|p| pair(p)).collect();
    let payload = [&pid.to_le_bytes()[..], &tail].concat();
    let req = Request { op, flags, request_id: 1, payload: &payload };
    match op {
        OP_SYMLINK => symlink(s, req, pid),
        OP_READLINK => readlink(s, req, pid),
        _ => stat(s, req, pid),
    }
}

/// /tmp/d, with the link /tmp/l to /tmp/d made by PID over the wire.
pub(super) fn linked() -> Store {
    let mut s = Store::new();
    s.mkdir("/tmp", 0).unwrap();
    s.mkdir("/tmp/d", 0).unwrap();
    assert_eq!(status(&send(&mut s, OP_SYMLINK, 0, PID, &["/tmp/l", "/tmp/d"])), 0);
    s
}

#[test]
fn a_link_made_over_the_wire_reads_back_to_its_maker_alone() {
    let mut s = linked();
    let rx = send(&mut s, OP_READLINK, 0, PID, &["/tmp/l"]);
    assert_eq!((status(&rx), &rx[HDR_LEN + 4..]), (0, &b"/tmp/d"[..]));
    assert_eq!(status(&send(&mut s, OP_READLINK, 0, PID + 1, &["/tmp/l"])), EACCES);
    assert_eq!(status(&send(&mut s, OP_SYMLINK, 0, PID, &["/data/l", "/x"])), EPERM);
}

#[test]
fn a_symlink_without_a_target_is_refused() {
    let mut s = linked();
    assert_ne!(status(&send(&mut s, OP_SYMLINK, 0, PID, &["/tmp/m"])), 0);
    assert_eq!(s.link_at("/tmp/m"), None);
}

#[test]
fn a_stat_that_does_not_follow_shows_the_link() {
    let mut s = linked();
    let rx = send(&mut s, OP_STAT, REQ_NOFOLLOW, PID, &["/tmp/l"]);
    assert_eq!(status(&rx), 0);
    let body = &rx[HDR_LEN + 4..];
    assert_eq!(u64::from_le_bytes(body[..8].try_into().unwrap()), 6, "the target length");
    assert_eq!(u32::from_le_bytes(body[8..12].try_into().unwrap()), 1 << 2, "FLAG_LINK alone");
    let dir = send(&mut s, OP_STAT, REQ_NOFOLLOW, PID, &["/tmp/d"]);
    assert_eq!(u32::from_le_bytes(dir[HDR_LEN + 12..HDR_LEN + 16].try_into().unwrap()) & 1, 1);
}

pub(super) fn walk_as(
    s: &Store,
    caller: Result<u32, i32>,
    op: u16,
    flags: u16,
    paths: &[&str],
) -> Option<i32> {
    let rest: Vec<u8> = paths.iter().flat_map(|p| pair(p)).collect();
    refusal(s, op, flags, &rest, || caller)
}

pub(super) fn walk(s: &Store, op: u16, flags: u16, paths: &[&str]) -> Option<i32> {
    walk_as(s, Ok(PID), op, flags, paths)
}

#[test]
fn no_request_goes_through_a_link() {
    let s = linked();
    for op in [OP_OPEN, OP_LIST, OP_STAT] {
        assert_eq!(walk(&s, op, 0, &["/tmp/l"]), Some(ELOOP), "op {op}");
    }
    assert_eq!(walk(&s, OP_OPEN, REQ_NOFOLLOW, &["/tmp/l"]), Some(ELOOP));
    assert_eq!(walk(&s, OP_UNLINK, 0, &["/tmp/l/x"]), Some(ELOOP));
    assert_eq!(walk(&s, OP_MKDIR, 0, &["/tmp/l/a/b"]), Some(ELOOP));
    assert_eq!(walk(&s, OP_RENAME, 0, &["/tmp/d", "/tmp/l/d"]), Some(ELOOP));
    assert_eq!(walk(&s, OP_MKDIR, 0, &["/tmp/l"]), Some(EEXIST));
}

#[test]
fn the_ops_on_a_link_itself_reach_their_handlers() {
    let s = linked();
    for op in [OP_UNLINK, OP_READLINK, OP_SYMLINK, OP_COPY] {
        assert_eq!(walk(&s, op, 0, &["/tmp/l"]), None, "op {op}");
    }
    assert_eq!(walk(&s, OP_RENAME, 0, &["/tmp/l", "/tmp/m"]), None);
    assert_eq!(walk(&s, OP_STAT, REQ_NOFOLLOW, &["/tmp/l"]), None);
    assert_eq!(walk(&s, OP_OPEN, 0, &["/tmp/d"]), None);
}
