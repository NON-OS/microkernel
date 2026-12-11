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

//! A held pack is held under every directory above it: removing or
//! renaming the directory of its family, /linux-packs or / is refused while a
//! run holds it (NKA-2026-131).

use super::{put, INSTALL, PACK, RUN};
use crate::vfs_store::Store;

const ABOVE: [&str; 5] = [PACK, "/linux-packs/alpine", "/linux-packs/alpine/", "/linux-packs", "/"];
const BESIDE: [&str; 5] = [
    "/linux-packs/alp",
    "/linux-packs/alpine2",
    "/linux-packs/debian",
    "/home",
    "/linux-packs/alpine/vim",
];

#[test]
fn every_directory_above_a_held_pack_is_held_and_no_other() {
    let mut s = Store::new();
    put(&mut s, PACK, INSTALL, b"v1");
    put(&mut s, "/linux-packs/debian/vim.pack", INSTALL, b"v1");
    let held = s.open(PACK, RUN, crate::store::OpenMode::READ).expect("the run opens it");
    for dir in ABOVE {
        assert!(s.held_under_another(dir, INSTALL), "{dir}");
        assert!(!s.held_under_another(dir, RUN), "its own hold does not stop the run: {dir}");
    }
    for dir in BESIDE {
        assert!(!s.held_under_another(dir, INSTALL), "{dir}");
    }
    s.close(held, RUN).expect("the run ends");
    for dir in ABOVE {
        assert!(!s.held_under_another(dir, INSTALL), "nothing holds it now: {dir}");
    }
}

#[test]
fn only_packs_are_held_under_a_directory() {
    let mut s = Store::new();
    put(&mut s, "/home/nonos/a.txt", INSTALL, b"a");
    s.open("/home/nonos/a.txt", RUN, crate::store::OpenMode::READ).expect("opens");
    for dir in ["/home/nonos", "/home", "/"] {
        assert!(!s.held_under_another(dir, INSTALL), "{dir}");
    }
}

#[test]
fn rmdir_and_rename_ask_the_hold_under_the_path_before_the_store_moves() {
    let rmdir = include_str!("../../capsule_vfs/src/server/handlers/rmdir.rs");
    let at = |s: &str| rmdir.find(s).unwrap_or(usize::MAX);
    assert!(at("store.held_under_another(&path, pid)") < at("store.rmdir(&path, recursive)"));
    let rename = include_str!("../../capsule_vfs/src/server/handlers/rename.rs");
    let at = |s: &str| rename.find(s).unwrap_or(usize::MAX);
    let ask = at("store.held_under_another(&old, pid) || store.held_under_another(&new, pid)");
    assert!(ask < at("store.rename_replacing(&old, &new)") && ask < at("store.rename(&old, &new)"));
}
