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

//! The reclaim of ended tool runs (ADR 0006, the reclaim page), through the
//! real mkdir handler: the create of run `n` by the caller the kernel roots
//! there removes the ended runs `m < n` of its tree, and nothing else. The
//! kernel is played by `root_of`, asked for the caller as `caller_root` names it.

use super::mkdir::mkdir;
use super::run_start::{reclaim_line, run_start};
use crate::files_fixture::put;
use crate::protocol::{decode_request, HDR_LEN, MKDIR_PARENTS, OP_MKDIR};
use crate::store::{OpenMode, Store, StoreError};
use crate::tests::link_wire::caller_root::{caller_root, Unanswered};

pub(super) const W: &str = "00000000000000aa";
pub(super) const RUN2: u32 = 31;
const RUN1: u32 = 32;
const CHILD: u32 = 33;
const NOWHERE: u32 = 34;
const TMP: u32 = 35;
pub(super) const UNKNOWN: u32 = 36;

pub(super) fn run(n: &str) -> String {
    format!("/tmp/cc/{W}.{n}")
}

/// The root the kernel answers for each pid, as root_ask.rs reads it.
pub(super) fn root_of(pid: u32) -> Result<Option<String>, Unanswered> {
    Ok(match pid {
        RUN2 => Some(run("2")),
        RUN1 => Some(run("1")),
        CHILD => Some(format!("{}/child/{W}.3", run("2"))),
        TMP => Some("/tmp".into()),
        UNKNOWN => return Err(Unanswered),
        p if p >= 100 => Some(format!("/tmp/cc/{W}.{}", p - 100)),
        _ => None,
    })
}

/// The status of OP_MKDIR of `path` from `sender` acting for `pid`.
pub(super) fn make(s: &mut Store, sender: u32, pid: u32, path: &str, tail: &[u8]) -> i32 {
    let payload = [&pid.to_le_bytes()[..], &[path.len() as u8], path.as_bytes(), tail].concat();
    let len = (payload.len() as u32).to_le_bytes();
    let head = [&0x4E4F_5646u32.to_le_bytes()[..], &[1, 0], &OP_MKDIR.to_le_bytes(), &[0; 8]];
    let b = [&head.concat()[..], &len, &payload].concat();
    let req = decode_request(&b).expect("a well formed frame");
    let rx = mkdir(s, req, sender, || caller_root(&payload, sender, root_of));
    i32::from_le_bytes(rx[HDR_LEN..HDR_LEN + 4].try_into().expect("a status word"))
}

/// The trees, `/tmp/rustc/x`, and an ended run 1 holding `out`, open.
pub(super) fn with_run1() -> (Store, u32) {
    let mut s = Store::new();
    for dir in ["/tmp", "/tmp/cc", "/tmp/rustc", &run("1")] {
        s.mkdir(dir, RUN1).expect("mkdir");
    }
    put(&mut s, "/tmp/rustc/x", b"x");
    put(&mut s, &format!("{}/out", run("1")), b"secret");
    let fd = s.open(&format!("{}/out", run("1")), RUN1, OpenMode::READ).expect("open");
    (s, fd)
}

#[test]
fn the_create_of_the_next_run_removes_the_ended_run_alone() {
    for (sender, pid) in [(RUN2, RUN2), (0, RUN2)] {
        let (mut s, fd) = with_run1();
        let found = run_start(&run("2"), false, s.names(), || Some(run("2")));
        let found = found.expect("a run start");
        assert_eq!(reclaim_line(&found), "[VFS] run reclaim /tmp/cc 1");
        assert_eq!(make(&mut s, sender, pid, &run("2"), &[]), 0, "sender {sender}");
        assert!(!s.exists(&run("1")) && !s.exists(&format!("{}/out", run("1"))));
        assert_eq!(s.read(fd, RUN1, 8), Err(StoreError::BadFd), "its descriptor closed");
        for kept in ["/tmp/cc", "/tmp/rustc", "/tmp/rustc/x", &run("2")] {
            assert!(s.exists(kept), "{kept} kept");
        }
    }
}

#[test]
fn an_older_root_never_takes_the_live_run() {
    let (mut s, _) = with_run1();
    s.mkdir(&run("2"), RUN2).expect("run 2 live");
    put(&mut s, &format!("{}/out", run("2")), b"live");
    assert_eq!(make(&mut s, RUN1, RUN1, &run("1"), &[]), crate::protocol::EEXIST);
    assert!(s.exists(&run("1")) && s.exists(&run("2")));
    s.rmdir(&run("1"), true).expect("run 1 gone");
    assert_eq!(make(&mut s, RUN1, RUN1, &run("1"), &[]), 0, "made again");
    assert!(s.exists(&run("2")) && s.exists(&format!("{}/out", run("2"))), "the live run stays");
}

#[test]
fn no_other_create_removes_anything() {
    let child = format!("{}/child", run("2"));
    let cases: [(u32, &str, &[u8]); 6] = [
        (CHILD, &format!("{child}/{W}.3"), &[]),
        (RUN2, &format!("{}/out", run("2")), &[]),
        (103, &run("3"), &[MKDIR_PARENTS]),
        (NOWHERE, &run("3"), &[]),
        (TMP, &run("3"), &[]),
        (RUN2, &run("3"), &[]),
    ];
    for (pid, path, tail) in cases {
        let (mut s, _) = with_run1();
        s.mkdir_all(&child, RUN2).expect("run 2 live");
        s.mkdir(&format!("{child}/{W}.1"), RUN2).expect("a run name below no tree");
        make(&mut s, pid, pid, path, tail);
        assert!(s.exists(&run("1")) && s.exists(&run("2")), "{pid} {path}: nothing removed");
        assert!(s.exists(&format!("{child}/{W}.1")), "{pid} {path}: below no tree");
    }
}
