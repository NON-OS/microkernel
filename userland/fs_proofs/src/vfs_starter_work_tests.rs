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

//! The work a starter held to no root lays for a root start (ADR 0024, the
//! work page, `starter_work`; `server/fs_gate/starter_work.rs`):
//! pid T makes, writes, reads and lists `<tree>/t.<T>.<w>/work` of a tree
//! with a bundle, makes and removes that root, and reaches nothing else of
//! the tree; the pid is the sender, never the payload. An ended starter
//! leaves no root past the next reap (store/fdtable/reap.rs).

use super::{open, pair, Trees, TABLE};
use crate::protocol::{
    OP_CHMOD, OP_COPY, OP_DIRSTAT, OP_LIST, OP_MKDIR, OP_OPEN, OP_READLINK, OP_RENAME, OP_RMDIR,
    OP_STAT, OP_SYMLINK, OP_TRUNCATE, OP_UNLINK, O_CREATE, O_WRITE,
};
use crate::server::tool_tree::{starter::starter_with, starter_served};

#[path = "vfs_work_reap_tests.rs"]
mod reap;

const T: u32 = 31;
const ROOT: &str = "/tmp/tc/cargo/t.31.abcdefghij-01234";
const WORK: &str = "/tmp/tc/cargo/t.31.abcdefghij-01234/work";

fn srv(op: u16, rest: &[u8], sender: u32, payload_pid: u32, trees: &Trees) -> bool {
    let payload = [&payload_pid.to_le_bytes()[..], rest].concat();
    starter_with(op, &payload, sender, crate::normalize, || true, trees)
}

fn by_t(op: u16, rest: &[u8]) -> bool {
    srv(op, rest, T, T, TABLE)
}

fn two(a: &str, b: &str) -> Vec<u8> {
    [pair(a), pair(b)].concat()
}

#[test]
fn the_starter_lays_lists_and_reads_its_work() {
    let file = format!("{WORK}/src/hello.c");
    assert!(by_t(OP_MKDIR, &pair(ROOT)) && by_t(OP_MKDIR, &pair(WORK)));
    assert!(by_t(OP_OPEN, &open(&file, O_CREATE | O_WRITE)) && by_t(OP_OPEN, &open(&file, 0)));
    for op in [OP_STAT, OP_LIST, OP_DIRSTAT, OP_TRUNCATE] {
        assert!(by_t(op, &pair(&file)) && by_t(op, &pair(WORK)), "op {op}");
    }
    for op in [OP_RENAME, OP_COPY] {
        assert!(by_t(op, &two(&file, &format!("{WORK}/b.c"))), "op {op}");
    }
    assert!(srv(OP_OPEN, &open(&file, 0), T, 99, TABLE), "the payload pid decides nothing");
}

#[test]
fn nothing_of_the_tree_past_its_work_and_no_other_pid() {
    let other = "/tmp/tc/cargo/t.32.abcdefghij-01234/work";
    let outside = [ROOT, "/tmp/tc/cargo", "/tmp/tc/cargo/00000000000000aa.1", other];
    for path in outside
        .into_iter()
        .chain([&format!("{ROOT}/tool")[..], "/tmp/cc/t.31.abcdefghij-01234/work"])
    {
        for op in [OP_STAT, OP_LIST, OP_DIRSTAT] {
            assert!(!by_t(op, &pair(path)), "op {op} {path}");
        }
        assert!(!by_t(OP_OPEN, &open(path, 0)) && !by_t(OP_OPEN, &open(path, O_CREATE)), "{path}");
    }
    assert!(!by_t(OP_MKDIR, &pair(&format!("{ROOT}/tool"))) && !by_t(OP_MKDIR, &pair(other)));
    assert!(!srv(OP_STAT, &pair(WORK), 32, T, TABLE), "the pid of the payload is not the starter");
    assert!(!srv(OP_STAT, &pair(WORK), 33, 33, TABLE), "a thread of T that is not T");
    assert!(!srv(OP_STAT, &pair(WORK), 0, T, TABLE), "sender 0");
    let rooted = [T.to_le_bytes().to_vec(), pair(WORK)].concat();
    assert!(!starter_with(OP_STAT, &rooted, T, crate::normalize, || false, TABLE));
    assert!(!starter_served(OP_STAT, &rooted, T, crate::normalize, || true), "every bundle none");
}

#[test]
fn moves_stay_in_one_work_and_no_link_or_mode_op_is_served() {
    let file = format!("{WORK}/a");
    let second = "/tmp/tc/cargo/t.31.abcdefghij-56789/work/a";
    for op in [OP_RENAME, OP_COPY] {
        for (a, b) in [("/home/nonos/a", &file[..]), (&file, "/home/nonos/a"), (&file, second)] {
            assert!(!by_t(op, &two(a, b)), "op {op} {a} {b}");
        }
        assert!(!by_t(op, &pair(&file)), "op {op} with one path");
    }
    for op in [OP_SYMLINK, OP_READLINK, OP_CHMOD] {
        assert!(!by_t(op, &pair(&file)), "op {op}");
    }
}

#[test]
fn the_starter_removes_its_root_and_reads_nothing_outside_work() {
    let left = format!("{ROOT}/out.o");
    for op in [OP_RMDIR, OP_UNLINK] {
        assert!(by_t(op, &pair(ROOT)) && by_t(op, &pair(&left)), "op {op}");
    }
    assert!(!by_t(OP_OPEN, &open(&left, 0)) && !by_t(OP_STAT, &pair(&left)));
    assert!(!by_t(OP_RMDIR, &pair("/tmp/tc/cargo")) && !by_t(OP_UNLINK, &pair("/tmp/tc/cargo/x")));
}

#[test]
fn the_tool_gate_asks_the_rule_after_its_own_for_a_caller_with_no_root() {
    let ask = include_str!("../../capsule_vfs/src/server/fs_gate/root_ask.rs");
    assert!(ask.contains("    }) || starter_held(req, sender_pid, root)\n}"));
    assert!(ask.contains("matches!(root.get(), CallerRoot::Unrooted)"));
}
