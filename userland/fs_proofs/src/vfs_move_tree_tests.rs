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

//! A tree moved or copied onto a directory that encloses a read-only tree
//! names its entries inside that tree: /a holding nonos-recon/allowed_signers,
//! renamed or copied to /etc, would stand at /etc/nonos-recon/allowed_signers.
//! The rename and copy handlers refuse it with the errno of every other
//! read-only refusal, and the store is left as it was. So is a single file
//! copied to a name inside a read-only tree.

use crate::files_fixture::{put, PID};
use crate::protocol::{Request, EACCES, HDR_LEN, OP_COPY, OP_RENAME};
use crate::server::{path, util};
use crate::store::Store;

#[path = "../../capsule_vfs/src/server/handlers/copy.rs"]
mod copy;
#[path = "../../capsule_vfs/src/server/handlers/rename.rs"]
mod rename;
#[path = "vfs_rename_old_tests.rs"]
mod rename_old;

const PLANT: &str = "/a/nonos-recon/allowed_signers";
const LANDS: &str = "/etc/nonos-recon/allowed_signers";
const RENAME: &str = include_str!("../../capsule_vfs/src/server/handlers/rename.rs");

/// A store holding /a/nonos-recon/allowed_signers, and /etc empty when `etc`.
fn planted(etc: bool) -> Store {
    let mut s = Store::new();
    for dir in ["/a", "/a/nonos-recon"] {
        s.mkdir(dir, PID).expect("mkdir");
    }
    put(&mut s, PLANT, b"key");
    if etc {
        s.mkdir("/etc", PID).expect("mkdir /etc");
    }
    s
}

fn send(s: &mut Store, op: u16, a: &str, b: &str, tail: &[u8]) -> i32 {
    let pid = PID.to_le_bytes();
    let parts = [&pid[..], &[a.len() as u8], a.as_bytes(), &[b.len() as u8], b.as_bytes(), tail];
    let payload = parts.concat();
    let req = Request { op, flags: 0, request_id: 1, payload: &payload };
    let rx = if op == OP_RENAME { rename::rename(s, req, PID) } else { copy::copy(s, req, PID) };
    i32::from_le_bytes(rx[HDR_LEN..HDR_LEN + 4].try_into().expect("a status word"))
}

#[test]
fn rename_of_a_tree_onto_a_directory_enclosing_a_read_only_tree_is_refused() {
    // An empty /etc would be replaced by the moved tree, as rename(2) replaces it.
    let cases: [(&str, &[u8], bool); 4] =
        [("/etc", &[], false), ("/etc", &[], true), ("/etc", &[1], true), ("/", &[], false)];
    for (new, tail, etc) in cases {
        let mut s = planted(etc);
        assert_eq!(send(&mut s, OP_RENAME, "/a", new, tail), EACCES, "{new} {tail:?} {etc}");
        assert!(s.exists(PLANT) && !s.exists(LANDS), "{new} {tail:?} {etc}");
    }
    let mut s = planted(false);
    assert_eq!(send(&mut s, OP_RENAME, "/a", "/b", &[]), 0, "a tree moves elsewhere");
    assert!(s.exists("/b/nonos-recon/allowed_signers") && !s.exists(PLANT));
}

#[test]
fn recursive_copy_onto_a_directory_enclosing_a_read_only_tree_is_refused() {
    for (dst, etc) in [("/etc", false), ("/", true)] {
        let mut s = planted(etc);
        assert_eq!(send(&mut s, OP_COPY, "/a", dst, &[1]), EACCES, "{dst}");
        assert!(!s.exists(LANDS), "{dst}");
    }
    let mut s = planted(false);
    assert_eq!(send(&mut s, OP_COPY, "/a", "/b", &[1]), 0, "a tree copies elsewhere");
    assert!(s.exists("/b/nonos-recon/allowed_signers") && s.exists(PLANT));
}

#[test]
fn copy_of_a_file_into_a_read_only_tree_is_refused() {
    for dst in [LANDS, "/capsules/x.elf"] {
        let mut s = planted(true);
        for dir in ["/etc/nonos-recon", "/capsules"] {
            s.mkdir(dir, 0).expect("vfs seeds the tree");
        }
        assert_eq!(send(&mut s, OP_COPY, PLANT, dst, &[]), EACCES, "{dst}");
        assert!(s.exists(PLANT) && !s.exists(dst), "{dst}");
    }
}

#[test]
fn rename_into_a_read_only_tree_is_refused() {
    let mut s = planted(true);
    s.mkdir("/etc/nonos-recon", 0).expect("vfs seeds the tree");
    assert_eq!(send(&mut s, OP_RENAME, PLANT, LANDS, &[]), EACCES);
    assert!(s.exists(PLANT) && !s.exists(LANDS));
}

#[test]
fn rename_asks_every_read_only_check_before_the_store_moves() {
    let at = |s: &str| RENAME.find(s).unwrap_or(usize::MAX);
    let moves = at("store.rename_replacing(&old, &new)").min(at("store.rename(&old, &new)"));
    for check in [
        "is_read_only(&old)",
        "|| is_read_only(&new)",
        "|| encloses_read_only(&old)",
        "|| encloses_read_only(&new)",
    ] {
        assert!(at(check) < moves, "{check}");
    }
    assert!(at("EACCES, &[]);") < moves);
}

#[path = "vfs_image_trees_tests.rs"]
mod image_trees;
