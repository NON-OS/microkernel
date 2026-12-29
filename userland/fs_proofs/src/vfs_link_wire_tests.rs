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

use super::link_walk::walk;
use super::links::{readlink, symlink};
use crate::files_fixture::PID;
use crate::protocol::{
    Request, EACCES, EPERM, HDR_LEN, OP_READLINK, OP_STAT, OP_SYMLINK, REQ_NOFOLLOW,
};
use crate::server::stat::stat;
use crate::store::{CallerRoot::Unrooted, Store};

pub(super) fn pair(text: &str) -> Vec<u8> {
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
        OP_SYMLINK => symlink(s, req, pid, || Unrooted),
        OP_READLINK => readlink(s, req, pid, || Unrooted),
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
) -> Result<Option<Vec<u8>>, i32> {
    let rest: Vec<u8> = paths.iter().flat_map(|p| pair(p)).collect();
    let payload = [&PID.to_le_bytes()[..], &rest, &[0, 0, 0, 0][..]].concat();
    let req = Request { op, flags, request_id: 1, payload: &payload };
    walk(s, &req, || caller, &crate::store::OneRoot::new(&|| Unrooted), |_| None)
}

/// The errno the link pass answers PID with, or None when it lets it on.
pub(super) fn refused(s: &Store, op: u16, flags: u16, paths: &[&str]) -> Option<i32> {
    walk_as(s, Ok(PID), op, flags, paths).err()
}

/// The paths a request of PID reaches once its links are followed.
pub(super) fn led(s: &Store, op: u16, flags: u16, paths: &[&str]) -> Vec<String> {
    let payload = walk_as(s, Ok(PID), op, flags, paths).unwrap().expect("a link on its way");
    let mut rest = &payload[4..];
    let mut out = Vec::new();
    for _ in paths {
        let len = usize::from(rest[0]);
        out.push(String::from_utf8(rest[1..=len].to_vec()).unwrap());
        rest = &rest[1 + len..];
    }
    assert_eq!(rest, [0, 0, 0, 0], "what follows the paths is kept");
    out
}

#[test]
fn a_link_under_a_read_only_tree_is_refused_with_its_errno() {
    let mut s = linked();
    for dir in ["/capsules", "/usr", "/bin"] {
        s.mkdir(dir, 0).expect("vfs seeds the tree");
        let link = format!("{dir}/l");
        assert_eq!(status(&send(&mut s, OP_SYMLINK, 0, PID, &[&link, "/tmp/d"])), EACCES, "{link}");
        assert_eq!(s.link_at(&link), None, "{link}");
    }
}
