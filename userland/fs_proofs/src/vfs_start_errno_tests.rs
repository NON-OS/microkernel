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

//! The code each refusal of the S5 rows gets (ADR 0024, the tests page and
//! the work page), asked through the four gates as vfs ships them: EACCES
//! from the rooted gate for a run, ENOENT from the tool gate for a starter.
//! Every bundle is none as shipped, so each request is first shown refused
//! by the pure S5 rule with a bundle given to its tree, then asked of the
//! gates; a request the rule grants with a bundle is not asked here.

use super::super::tests::pair;
use super::four_gates_tests::{ask, ask_raw, R, ROOTED, UNROOTED};
use crate::protocol::{EACCES, ENOENT, OP_COPY, OP_LIST, OP_MKDIR, OP_OPEN, OP_RENAME, OP_STAT};
use crate::protocol::{O_TRUNC, O_WRITE};
use crate::server::rooted::own::own_with;
use crate::server::tool_tree::starter::starter_with;
use crate::store::Store;

/// The tree of the harness roots and of one other row, each with a bundle.
const BUNDLED: &[(&str, Option<&str>)] =
    &[("/tmp/rustc", Some("rustc")), ("/tmp/tc/clang", Some("llvm"))];
/// The work of the starter `UNROOTED` (62) in that tree.
const ROOT: &str = "/tmp/rustc/t.62.abcdefghij-01234";
const MINE: &str = "/tmp/rustc/t.62.abcdefghij-01234/work/a";
/// Another sender than 62, unrooted in the kernel of the test.
const OTHER: u32 = 66;

/// The payload of `pid` naming `paths`, then `tail`.
fn payload(pid: u32, paths: &[&str], tail: &[u8]) -> Vec<u8> {
    let named: Vec<u8> = paths.iter().flat_map(|p| pair(p)).collect();
    [&pid.to_le_bytes()[..], &named, tail].concat()
}

/// The status the gates give a run of R, once the rule of its bundle
/// refuses the request too.
fn run(s: &Store, op: u16, paths: &[&str], tail: &[u8]) -> i32 {
    let body = payload(ROOTED, paths, tail);
    assert!(!own_with(op, &body[4..], R, crate::normalize, BUNDLED), "op {op} {paths:?}");
    ask_raw(s, ROOTED, op, &body).0
}

/// The status the gates give `sender` for the starter 62, once its rule
/// with a bundle, for a caller with a root or not, refuses it too.
fn starter(s: &Store, sender: u32, op: u16, paths: &[&str], unrooted: bool) -> i32 {
    let body = payload(UNROOTED, paths, &[]);
    assert!(!starter_with(op, &body, sender, crate::normalize, || unrooted, BUNDLED));
    ask(s, sender, UNROOTED, op, paths).0
}

#[test]
fn a_run_refused_beside_its_root_gets_eacces() {
    let s = Store::new();
    let a = format!("{R}/a");
    let rows: [(u16, &[&str]); 8] = [
        (OP_LIST, &["/toolchains"]),
        (OP_STAT, &["/toolchains/llvm"]),
        (OP_STAT, &["/toolchains/rustcx"]),
        (OP_STAT, &["/toolchains/rustc/../llvm"]),
        (OP_STAT, &["/capsules/tc-clang.manifest.bin"]),
        (OP_MKDIR, &["/toolchains/rustc/x"]),
        (OP_RENAME, &["/toolchains/rustc/a", &a]),
        (OP_COPY, &["/toolchains/rustc/a", &a]),
    ];
    for (op, paths) in rows {
        assert_eq!(run(&s, op, paths, &[]), EACCES, "op {op} {paths:?}");
    }
    let file = "/toolchains/rustc/bin/rustc";
    for flags in [&0u32.to_le_bytes()[..], &O_WRITE.to_le_bytes(), &[], &[0, 0]] {
        assert_eq!(run(&s, OP_OPEN, &["/toolchains"], flags), EACCES, "{flags:?}");
    }
    for flags in [&O_WRITE.to_le_bytes()[..], &O_TRUNC.to_le_bytes(), &[], &[0, 0]] {
        assert_eq!(run(&s, OP_OPEN, &[file], flags), EACCES, "{flags:?}");
    }
}

#[test]
fn a_starter_refused_in_a_tool_tree_gets_enoent_and_a_run_eacces() {
    let s = Store::new();
    let left = format!("{ROOT}/out.o");
    let rows: [(u16, &[&str]); 5] = [
        (OP_STAT, &["/tmp/rustc/t.65.abcdefghij-01234/work/a"]),
        (OP_LIST, &["/tmp/rustc"]),
        (OP_STAT, &[&left]),
        (OP_RENAME, &["/tmp/x", MINE]),
        (OP_COPY, &["/tmp/x", MINE]),
    ];
    for (op, paths) in rows {
        assert_eq!(starter(&s, UNROOTED, op, paths, true), ENOENT, "op {op} {paths:?}");
    }
    assert_eq!(starter(&s, OTHER, OP_STAT, &[MINE], true), ENOENT, "another sender than 62");
    assert_eq!(starter(&s, ROOTED, OP_STAT, &[MINE], false), EACCES, "a rooted caller");
}
