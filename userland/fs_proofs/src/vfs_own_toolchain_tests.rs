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

//! The rule of the rooted gate for a run of a tree with a bundle (ADR
//! 0024, the table page; the clients page, the signed files;
//! `server/fs_gate/own_toolchain.rs`): it reads its own bundle and the
//! three signed files of each row of that bundle, and nothing else; with
//! every bundle none it grants nothing, so each answer is that of main.

use crate::protocol::{
    OP_COPY, OP_DIRSTAT, OP_LIST, OP_MKDIR, OP_OPEN, OP_RENAME, OP_RMDIR, OP_STAT, OP_SYMLINK,
    OP_UNLINK, O_APPEND, O_CREATE, O_TRUNC, O_WRITE,
};
use crate::server::rooted::{own::own_with, own_toolchain, within};
use crate::tests::link_wire::caller_root::{held_by, CallerRoot};

#[path = "vfs_own_signed_tests.rs"]
mod signed;
#[path = "vfs_starter_work_tests.rs"]
mod starter_work;

pub(super) type Trees = [(&'static str, Option<&'static str>)];
pub(super) const TABLE: &Trees = &[
    ("/tmp/cc", None),
    ("/tmp/tc/cargo", Some("rustc")),
    ("/tmp/tc/rustc", Some("rustc")),
    ("/tmp/tc/clang", Some("llvm")),
];
const ROOT: &str = "/tmp/tc/cargo/00000000000000aa.1";

pub(super) fn pair(path: &str) -> Vec<u8> {
    [&[u8::try_from(path.len()).expect("short")][..], path.as_bytes()].concat()
}

pub(super) fn open(path: &str, flags: u32) -> Vec<u8> {
    [pair(path), flags.to_le_bytes().to_vec()].concat()
}

pub(super) fn own(op: u16, rest: &[u8], trees: &Trees) -> bool {
    own_with(op, rest, ROOT, crate::normalize, trees)
}

#[test]
fn a_run_reads_its_own_bundle_and_stats_toolchains() {
    for path in ["/toolchains/rustc", "/toolchains/rustc/bin/rustc", "/toolchains//rustc/./lib"] {
        for op in [OP_STAT, OP_LIST, OP_DIRSTAT] {
            assert!(own(op, &pair(path), TABLE), "op {op} {path}");
        }
        assert!(own(OP_OPEN, &open(path, 0), TABLE), "{path}");
    }
    assert!(own(OP_STAT, &pair("/toolchains"), TABLE));
    assert!(
        !own(OP_LIST, &pair("/toolchains"), TABLE) && !own(OP_DIRSTAT, &pair("/toolchains"), TABLE)
    );
    assert!(!own(OP_OPEN, &open("/toolchains", 0), TABLE));
}

#[test]
fn no_other_bundle_no_write_and_no_path_before_it_is_normalized() {
    let others = ["/toolchains/llvm", "/toolchains/rustcx", "/toolchains/rustc/../llvm/bin"];
    for path in others.into_iter().chain(["/toolchains/rustc/./../llvm", "/tmp/tc/rustc"]) {
        for op in [OP_STAT, OP_LIST, OP_DIRSTAT] {
            assert!(!own(op, &pair(path), TABLE), "op {op} {path}");
        }
        assert!(!own(OP_OPEN, &open(path, 0), TABLE), "{path}");
    }
    let file = "/toolchains/rustc/bin/rustc";
    for flags in [O_WRITE, O_CREATE, O_TRUNC, O_APPEND] {
        assert!(!own(OP_OPEN, &open(file, flags), TABLE), "flags {flags}");
    }
    let cut = [pair(file), vec![0, 0]].concat();
    assert!(!own(OP_OPEN, &pair(file), TABLE) && !own(OP_OPEN, &cut, TABLE), "flags cut short");
    for op in [OP_MKDIR, OP_UNLINK, OP_RMDIR, OP_SYMLINK] {
        assert!(!own(op, &pair(file), TABLE), "op {op}");
    }
    let two = [pair(file), pair(&format!("{ROOT}/x"))].concat();
    assert!(!own(OP_RENAME, &two, TABLE) && !own(OP_COPY, &two, TABLE));
}

#[test]
fn with_no_bundle_of_the_root_tree_nothing_is_granted() {
    let none: &Trees = &[("/tmp/tc/cargo", None), ("/tmp/tc/rustc", Some("rustc"))];
    let asks = [
        (OP_STAT, pair("/toolchains")),
        (OP_STAT, pair("/toolchains/rustc")),
        (OP_OPEN, open("/toolchains/rustc/bin/rustc", 0)),
        (OP_STAT, pair("/capsules/tc-rustc.manifest.bin")),
    ];
    for (op, rest) in &asks {
        assert!(!own(*op, rest, none), "op {op}");
        assert!(!own_with(*op, rest, "/work/x", crate::normalize, TABLE), "op {op}");
        assert!(!own_toolchain(*op, rest, ROOT, crate::normalize), "op {op}");
        let payload = [&9u32.to_le_bytes()[..], rest].concat();
        let rooted = CallerRoot::Rooted(ROOT.into());
        let main = within(*op, rest, ROOT, crate::normalize);
        assert_eq!(held_by(*op, &payload, (9, false), crate::normalize, || &rooted), main);
    }
}

#[test]
fn the_rule_is_asked_after_within_and_reads_as_the_read_only_gate() {
    let gate = include_str!("../../capsule_vfs/src/server/fs_gate/caller_root.rs");
    assert!(gate.contains(
        "within(op, rest, root, &normalize) || own_toolchain(op, rest, root, normalize)"
    ));
    let read = crate::server::read_only::writes;
    assert!(!read(OP_OPEN, &open("/toolchains/rustc/bin/rustc", 0), crate::normalize));
    assert!(read(OP_OPEN, &open("/toolchains/rustc/bin/rustc", O_WRITE), crate::normalize));
}
