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

//! `/toolchains` read only: every write under it refused, every read left
//! to the store, and no removal or move of the root that holds it.

use super::guard_tests::pair;
use super::read_only::writes;
use crate::protocol::{
    OP_CHMOD, OP_COPY, OP_DIRSTAT, OP_JOURNAL_TOUCH, OP_LIST, OP_MKDIR, OP_OPEN, OP_RMDIR,
    OP_SETTIMES, OP_STAT, OP_STORE_INSTALL, OP_STORE_PERSIST, OP_STORE_REMOVE, OP_STORE_UNINSTALL,
    OP_TRUNCATE, OP_UNLINK, O_APPEND, O_CREATE, O_EXCL, O_TRUNC, O_WRITE,
};

const GATE: &str = include_str!("../../capsule_vfs/src/server/fs_gate.rs");
const DISPATCH: &str = include_str!("../../capsule_vfs/src/server/dispatch.rs");
const ERRNO: &str = include_str!("../../capsule_vfs/src/protocol/errno.rs");

/// `/toolchains` and paths below it, as a client may spell them.
const TOOLCHAIN_SPELLINGS: [&str; 7] = [
    "/toolchains",
    "/toolchains/rust/bin/rustc",
    "//toolchains/x",
    "/./toolchains",
    "/toolchains/",
    "/toolchains/rust//bin",
    "toolchains/x",
];

pub(super) fn w(op: u16, rest: &[u8]) -> bool {
    writes(op, rest, crate::normalize)
}

pub(super) fn open(path: &str, flags: u32) -> Vec<u8> {
    let mut rest = pair(path);
    rest.extend_from_slice(&flags.to_le_bytes());
    rest
}

pub(super) fn two(a: &str, b: &str) -> Vec<u8> {
    let mut rest = pair(a);
    rest.extend_from_slice(&pair(b));
    rest
}

#[test]
fn every_op_naming_a_path_under_toolchains_that_writes_is_refused() {
    for op in [
        OP_MKDIR,
        OP_UNLINK,
        OP_TRUNCATE,
        OP_CHMOD,
        OP_SETTIMES,
        OP_JOURNAL_TOUCH,
        OP_STORE_PERSIST,
        OP_STORE_REMOVE,
        OP_STORE_INSTALL,
        OP_STORE_UNINSTALL,
        OP_RMDIR,
    ] {
        for path in TOOLCHAIN_SPELLINGS {
            assert!(w(op, &pair(path)), "op {op} {path}");
        }
    }
}

#[test]
fn reads_under_toolchains_are_left_to_the_store() {
    for op in [OP_STAT, OP_LIST, OP_DIRSTAT] {
        assert!(!w(op, &pair("/toolchains/rust/bin")), "op {op}");
    }
    assert!(!w(OP_OPEN, &open("/toolchains/rust/bin/rustc", 0)));
    assert!(!w(OP_COPY, &two("/toolchains/rust/bin/rustc", "/work/rustc")));
}

#[test]
fn open_under_toolchains_that_would_write_is_refused() {
    for flags in [O_CREATE, O_TRUNC, O_APPEND, O_WRITE, O_CREATE | O_EXCL] {
        assert!(w(OP_OPEN, &open("/toolchains/rust/new", flags)), "flags {flags}");
    }
    assert!(w(OP_OPEN, &pair("/toolchains/rust/new")), "flags missing");
    let mut cut = pair("/toolchains/rust/new");
    cut.extend_from_slice(&[0, 0]);
    assert!(w(OP_OPEN, &cut), "flags cut short");
}

#[test]
fn path_that_does_not_normalize_is_taken_as_a_write() {
    assert!(w(OP_MKDIR, &[3, 0xff, 0xfe, 0xfd]));
    assert!(w(OP_MKDIR, &pair("/toolchains/../x")));
}

#[test]
fn dispatch_asks_the_read_only_gate_before_any_handler_with_erofs() {
    let tool = DISPATCH.find("tool_refusal(").expect("tool gate");
    let ro = DISPATCH.find("read_only_refusal(&req)").expect("read only gate");
    let first = DISPATCH.find("OP_OPEN => handlers::open").expect("handlers");
    let bump = DISPATCH.find("if mutates(req.op)").expect("generation bump");
    assert!(tool < ro && ro < first && ro < bump);
    assert!(GATE.contains("read_only::writes(req.op, rest, normalize)"));
    assert!(GATE.contains("EROFS, &[])"));
    assert!(ERRNO.contains("pub const EROFS: i32 = -30;"));
}

#[path = "vfs_move_tree_tests.rs"]
mod move_tree;
#[path = "vfs_read_only_store_tests.rs"]
mod store;
