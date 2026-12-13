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

//! The tool trees of vfs, past the gate of one request: sender 0 held to
//! the root of the pid it acts for, a tree carried by none, the two lists
//! of vfs and the kernel equal, the trees made at seed, every walk leaving
//! them out, and dispatch.rs asking the gate before any handler.

use super::tool_tree::tool_served;
use super::tool_tree_tests::{served, two, A, B, CHILD_A, DEAD, HOLDER, UNROOTED};
use crate::files_fixture::{put, PID};
use crate::protocol::{OP_COPY, OP_LIST, OP_OPEN, OP_RENAME, OP_RMDIR, OP_STAT, OP_TRUNCATE};
use crate::store::owned::{hidden, TOOL_TREES};
use crate::store::{OpenMode, Store, StoreError};

const KERNEL: &str = include_str!("../../../src/security/local_build/tool_trees.rs");
const VFS: &str = include_str!("../../capsule_vfs/src/store/owned/tool_trees.rs");
const SEED: &str = include_str!("../../capsule_vfs/src/store/fdtable/seed.rs");
const GATE: &str = include_str!("../../capsule_vfs/src/server/fs_gate.rs");
const ASK: &str = include_str!("../../capsule_vfs/src/server/fs_gate/root_ask.rs");
const DISPATCH: &str = include_str!("../../capsule_vfs/src/server/dispatch.rs");

#[test]
fn sender_0_acting_for_a_child_reaches_the_root_of_that_child_alone() {
    let own = format!("{A}/child/1/out");
    assert!(served(OP_OPEN, &pair(&own), 0, CHILD_A));
    let (other, sibling, pack) =
        (format!("{B}/child/1/out"), format!("{A}/child/2"), format!("{A}/tool/x"));
    for path in [B, &other, &pack, A, &sibling] {
        for op in [OP_OPEN, OP_STAT, OP_LIST] {
            assert!(!served(op, &pair(path), 0, CHILD_A), "op {op} on {path}");
        }
    }
    for pid in [0, UNROOTED, HOLDER, DEAD] {
        assert!(!served(OP_STAT, &pair(&own), 0, pid), "sender 0 for {pid}");
    }
    assert!(served(OP_STAT, &pair("/docs"), 0, 0), "outside the trees, as before");
    let for_0 = [&[0; 4][..], &pair(&own)].concat();
    let rooted = |_| Some(format!("{A}/child/1"));
    assert!(!tool_served(OP_STAT, &for_0, 0, crate::normalize, rooted), "pid 0 has no root");
}

#[test]
fn a_path_that_holds_a_tool_tree_is_carried_whole_by_no_one() {
    let ask = |op, rest: &[u8]| {
        tool_served(op, &[&[0; 4][..], rest].concat(), 0, crate::normalize, |_| None)
    };
    for path in ["/tmp", "/", "/tmp/"] {
        for op in [OP_RMDIR, OP_COPY, OP_RENAME] {
            let rest = if matches!(op, OP_RENAME | OP_COPY) { two(path, "/x") } else { pair(path) };
            assert!(!ask(op, &rest), "op {op} on {path}");
        }
        for op in [OP_STAT, OP_OPEN, OP_TRUNCATE] {
            assert!(ask(op, &pair(path)), "op {op} on {path} carries nothing");
        }
    }
    let mut s = Store::new();
    s.mkdir("/tmp", PID).expect("mkdir");
    assert_eq!(s.open("/tmp", PID, OpenMode::REPLACE), Err(StoreError::IsDir));
}

/// The quoted strings of the lines of `src` that hold `key`.
fn quoted<'a>(src: &'a str, key: &str) -> Vec<&'a str> {
    let lines = src.lines().filter(|l| l.contains(key));
    lines.flat_map(|l| l.split('"').skip(1).step_by(2)).collect()
}

#[test]
fn the_vfs_list_is_the_kernel_list() {
    let kernel = quoted(KERNEL, "tree: \"");
    let vfs = quoted(VFS, "pub const TOOL_TREES");
    assert_eq!(kernel.len(), KERNEL.matches("    ToolTree {").count(), "a tree not read");
    assert_eq!(vfs, kernel, "a tree in one list and not the other");
    assert_eq!(TOOL_TREES.to_vec(), vfs);
}

#[test]
fn the_seed_makes_every_tree_and_every_walk_leaves_them_out() {
    let seed = &SEED[SEED.find("pub fn seed(").expect("seed moved")..];
    let tmp = seed.find("self.mkdir_all(\"/tmp\", 0);").expect("no /tmp");
    let trees = seed.find("for tree in crate::store::owned::TOOL_TREES {").expect("no tool trees");
    assert!(tmp < trees && seed[trees..].starts_with(
        "for tree in crate::store::owned::TOOL_TREES {\n            let _ = self.mkdir_all(tree, 0);"));
    let mut s = Store::new();
    for d in ["/tmp", "/tmp/cc", A, &format!("{A}/tool")] {
        s.mkdir(d, PID).expect("mkdir");
    }
    put(&mut s, &format!("{A}/tool/f"), b"pack");
    put(&mut s, "/tmp/notes", b"n");
    let listed = s.list("/tmp", 4096, 9);
    assert!(listed.windows(10).any(|w| w == b"/tmp/notes"));
    assert!(!listed.windows(7).any(|w| w == b"/tmp/cc"), "a listing of /tmp shows a tool tree");
    assert!(hidden(A) && hidden("/tmp/rustc") && !hidden("/tmp/ccx") && !hidden("/tmp"));
}

#[test]
fn dispatch_asks_the_tool_gate_before_any_handler() {
    let body = &DISPATCH[DISPATCH.find("pub fn dispatch(").expect("dispatch moved")..];
    let tool = body.find("fs_gate::tool_refusal(&req, sender_pid)").expect("no tool gate");
    assert!(tool < body.find("match req.op").expect("match moved"));
    let refusal = &GATE[GATE.find("pub fn tool_refusal(").expect("tool_refusal moved")..];
    assert!(refusal.contains("root_ask::tool_held(req, sender_pid)") && refusal.contains("ENOENT"));
    let held = &ASK[ASK.find("pub(super) fn tool_held(").expect("tool_held moved")..];
    assert!(held.contains("tool_tree::tool_served(req.op, req.payload, sender_pid, normalize,"));
    assert!(held.contains("with_root(pid, |root| root.map(String::from)).flatten()"));
}

fn pair(path: &str) -> Vec<u8> {
    super::guard_tests::pair(path)
}
