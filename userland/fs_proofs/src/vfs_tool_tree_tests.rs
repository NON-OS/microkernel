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

//! The tool trees of vfs (capsule_vfs/src/store/owned/tool_trees.rs,
//! server/fs_gate/tool_tree.rs; ADR 0006, T1): no owner and no registry name
//! reaches `/tmp/cc` or `/tmp/rustc`, only a caller the kernel roots inside
//! the tree, inside that root, and the client of the kernel (sender 0) is
//! held to the root of the pid it acts for. The shipping rules, included by
//! path, composed as refuse.rs composes them, the kernel played by `ROOTS`.

use super::guard_tests::pair;
use super::owned::{owns, tree_of};
use super::reach::{caller_of, owned_reaches};
use super::rooted::within;
use super::tool_tree::tool_served;
use crate::protocol::{OP_COPY, OP_LIST, OP_OPEN, OP_RENAME, OP_STAT};

pub(super) const A: &str = "/tmp/cc/00000000000000aa.1";
pub(super) const B: &str = "/tmp/cc/00000000000000aa.2";
pub(super) const UNROOTED: u32 = 20;
const OUTSIDE: u32 = 21;
/// Holds `tool.cc-test` on 5262, unrooted: a copy started by the signed form.
pub(super) const HOLDER: u32 = 22;
pub(super) const RUN_A: u32 = 23;
pub(super) const CHILD_A: u32 = 24;
pub(super) const DEAD: u32 = 25;

/// The root the kernel answers for each pid: None for one held to no root.
fn root_of(pid: u32) -> Option<Option<String>> {
    match pid {
        UNROOTED | HOLDER => Some(None),
        OUTSIDE => Some(Some("/tmp".into())),
        RUN_A => Some(Some(A.into())),
        CHILD_A => Some(Some(format!("{A}/child/1"))),
        _ => None,
    }
}

fn holder(name: &[u8]) -> Option<(u32, u32)> {
    (name == b"tool.cc-test").then_some((HOLDER, 5262))
}

/// Whether vfs serves `op` with `rest` from `sender` acting for `pid`, as
/// dispatch.rs runs the gates: the root of its caller, sender 0 acting for
/// a pid included (root_ask.rs `held`), the owned trees, then the tool trees.
pub(super) fn served(op: u16, rest: &[u8], sender: u32, pid: u32) -> bool {
    let mut payload = pid.to_le_bytes().to_vec();
    payload.extend_from_slice(rest);
    let caller = caller_of(sender, pid);
    let held = caller == 0
        || match root_of(caller) {
            Some(None) => true,
            Some(Some(root)) => within(op, rest, &root, crate::normalize),
            None => false,
        };
    let owned =
        caller == 0 || owned_reaches(op, rest, crate::normalize, |t| owns(t, caller, holder));
    held && owned && tool_served(op, &payload, sender, crate::normalize, |p| root_of(p).flatten())
}

pub(super) fn two(a: &str, b: &str) -> Vec<u8> {
    let mut out = pair(a);
    out.extend(pair(b));
    out
}

/// Every op code the gate reads a path from (paths.rs).
fn path_ops() -> Vec<u16> {
    (0..=u16::MAX).filter(|&op| super::paths::named(op, &pair("/"))[0].is_some()).collect()
}

#[test]
fn no_unrooted_sender_none_rooted_outside_and_not_the_name_holder_reach_a_tool_tree() {
    let pack = format!("{A}/tool/sysroot");
    let paths: [&str; 5] = ["/tmp/cc", A, &pack, "/tmp/rustc/x", "/tmp//cc/./y"];
    for op in path_ops() {
        for path in paths {
            for who in [UNROOTED, OUTSIDE, HOLDER, DEAD] {
                assert!(!served(op, &pair(path), who, who), "op {op} on {path} by {who}");
                assert!(!served(op, &two(path, "/tmp/x"), who, who), "op {op} from {path}");
                if matches!(op, OP_RENAME | OP_COPY) {
                    assert!(!served(op, &two("/tmp/x", path), who, who), "op {op} to {path}");
                }
            }
        }
    }
    assert!(tree_of(A).is_none(), "a tool tree has no owner entry");
    assert!(served(OP_STAT, &pair("/tmp/ccx"), UNROOTED, UNROOTED), "a name that only begins so");
    assert!(served(OP_LIST, &pair("/tmp"), UNROOTED, UNROOTED));
}

#[test]
fn a_sender_rooted_in_its_run_reaches_that_run_alone() {
    for op in path_ops().into_iter().filter(|&op| super::rooted::rooted_op(op)) {
        let f = format!("{A}/tool/f");
        let rest =
            if matches!(op, OP_RENAME | OP_COPY) { two(&f, &format!("{A}/g")) } else { pair(&f) };
        assert!(served(op, &rest, RUN_A, RUN_A), "op {op} in its run");
        let other = if matches!(op, OP_RENAME | OP_COPY) { two(&f, B) } else { pair(B) };
        assert!(!served(op, &other, RUN_A, RUN_A), "op {op} into another run");
    }
    let dotted = format!("{A}/../00000000000000aa.2/f");
    for path in ["/tmp/cc", "/tmp/rustc/x", &dotted] {
        assert!(!served(OP_OPEN, &pair(path), RUN_A, RUN_A), "{path}");
    }
}
