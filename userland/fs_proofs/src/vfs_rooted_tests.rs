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

//! A caller held to a file root (capsule_vfs fs_gate/rooted.rs): a program
//! this machine built reaches the tree its parent gave it, through every op
//! that names a path, and nothing else. The rule is the shipping one,
//! included by path; the paths are normalized by the handlers' own normalize.

// Whole, for the two rules these tests hold the handlers to.
#[allow(dead_code, unused_imports)]
#[path = "../../../src/security/local_build/rules.rs"]
mod kernel_rules;

use super::guard_tests::pair;
use super::rooted::{inside, rooted_op, within};
use crate::normalize;
use crate::protocol::{
    OP_CHMOD, OP_CLOSE, OP_COPY, OP_DIRSTAT, OP_GENERATION, OP_HEALTHCHECK, OP_JOURNAL_LIST,
    OP_JOURNAL_TOUCH, OP_LIST, OP_MKDIR, OP_OPEN, OP_READ, OP_RENAME, OP_RMDIR, OP_SEARCH, OP_SEEK,
    OP_SETTIMES, OP_STAT, OP_STORE_INSTALL, OP_STORE_PERSIST, OP_STORE_REMOVE, OP_STORE_STATUS,
    OP_STORE_UNINSTALL, OP_TRUNCATE, OP_UNLINK, OP_USAGE, OP_WRITE,
};

const ROOT: &str = "/home/ws/crate";
const ONE_PATH: [u16; 10] = [
    OP_OPEN,
    OP_STAT,
    OP_LIST,
    OP_MKDIR,
    OP_UNLINK,
    OP_RMDIR,
    OP_TRUNCATE,
    OP_CHMOD,
    OP_SETTIMES,
    OP_DIRSTAT,
];

fn two(a: &str, b: &str) -> Vec<u8> {
    let mut out = pair(a);
    out.extend(pair(b));
    out
}

#[test]
fn every_path_op_reaches_inside_its_root_and_nowhere_else() {
    for op in ONE_PATH {
        for ok in [
            ROOT,
            "/home/ws/crate/src/main.rs",
            "/home/ws/crate/target/debug/build",
            "/home/ws/crate/./src",
        ] {
            assert!(within(op, &pair(ok), ROOT, normalize), "op {op} on {ok}");
        }
        for out in [
            "/",
            "/home/ws",
            "/home/ws/crate2/x",
            "/home/ws/cratex",
            "/home/ws/crate/../other",
            "/home/ws/crate/src/../../crate2",
            "/linux-home/key/wallet",
            "/capsules/vfs.elf",
            "relative/path",
        ] {
            assert!(!within(op, &pair(out), ROOT, normalize), "op {op} reached {out}");
        }
    }
}

#[test]
fn a_rename_or_copy_holds_both_paths_to_the_root() {
    for op in [OP_RENAME, OP_COPY] {
        assert!(within(op, &two("/home/ws/crate/a", "/home/ws/crate/b"), ROOT, normalize));
        assert!(
            !within(op, &two("/home/ws/crate/a", "/home/ws/b"), ROOT, normalize),
            "out by the second"
        );
        assert!(
            !within(op, &two("/etc/secret", "/home/ws/crate/b"), ROOT, normalize),
            "in by the first"
        );
        assert!(!within(op, &pair("/home/ws/crate/a"), ROOT, normalize), "a missing second path");
    }
}

#[test]
fn a_request_missing_its_path_is_refused() {
    for op in ONE_PATH {
        assert!(!within(op, &[], ROOT, normalize), "op {op} with no path");
        assert!(!within(op, &[9, b'/'], ROOT, normalize), "op {op} with a short path");
    }
}

#[test]
fn store_wide_package_and_journal_ops_are_refused_whatever_they_name() {
    for op in [
        OP_SEARCH,
        OP_USAGE,
        OP_JOURNAL_LIST,
        OP_JOURNAL_TOUCH,
        OP_STORE_STATUS,
        OP_STORE_PERSIST,
        OP_STORE_REMOVE,
        OP_STORE_INSTALL,
        OP_STORE_UNINSTALL,
        OP_GENERATION,
        0,
        99,
        u16::MAX,
    ] {
        assert!(!rooted_op(op), "op {op}");
        assert!(!within(op, &pair("/home/ws/crate/x"), ROOT, normalize), "op {op}");
    }
    for op in [OP_CLOSE, OP_READ, OP_WRITE, OP_SEEK, OP_HEALTHCHECK] {
        assert!(within(op, &7u32.to_le_bytes(), ROOT, normalize), "handle op {op}");
    }
}

#[test]
fn the_component_rule_is_the_kernels() {
    let roots = ["/", "/a", "/a/b", "/home/ws/crate", "/ab"];
    let paths =
        ["/", "/a", "/ab", "/a/b", "/a/bc", "/a/b/c", "/home/ws/crate", "/home/ws/crate2", "/b"];
    for r in roots {
        for p in paths {
            assert_eq!(inside(r, p), kernel_rules::inside_root(r, p), "{r} {p}");
        }
    }
    // What the kernel stamps as a root, vfs normalize leaves as it is, so
    // the two meet on the same spelling.
    for asked in ["/home/ws/crate", "/home//ws/./crate/", "/home/ws/x/../crate"] {
        let root = kernel_rules::normalize(asked).unwrap();
        assert_eq!(normalize(&root).as_deref(), Some(root.as_str()), "{asked}");
    }
}
