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

//! Copies, renames and removals that would carry a tree into, out of or
//! over `/toolchains`, and no store entry standing under it: a handle opened
//! there carries no write, and a record a disk holds there is never loaded.

use super::super::guard_tests::pair;
use super::{open, two, w};
use crate::files_fixture::PID;
use crate::protocol::{OP_COPY, OP_MKDIR, OP_OPEN, OP_RENAME, OP_RMDIR, O_CREATE};
use crate::store::toolchains::{under, TOOLCHAINS};
use crate::store::OpenMode;
use crate::tests::vfs_bundles_tests::fixture::{program, shelved, store_over};
use crate::{encloses_read_only, is_read_only};

const OPEN: &str = include_str!("../../capsule_vfs/src/server/handlers/open.rs");
const PACKAGES: &str = include_str!("../../capsule_vfs/src/store/fdtable/packages.rs");

#[test]
fn toolchains_is_a_read_only_root_and_root_holds_it() {
    assert_eq!(TOOLCHAINS, "/toolchains");
    for path in ["/toolchains", "/toolchains/rust/bin/rustc"] {
        assert!(is_read_only(path) && under(path), "{path}");
    }
    for path in ["//toolchains/x", "/./toolchains", "toolchains"] {
        assert!(under(path), "{path}");
    }
    for path in ["/toolchainsx", "/work/toolchains"] {
        assert!(!is_read_only(path) && !under(path), "{path}");
    }
    assert!(encloses_read_only("/"));
}

#[test]
fn handle_opened_under_toolchains_cannot_write() {
    let mut s = store_over(vec![shelved("rust", &[program("rustc", b"elf")])]);
    let path = "/toolchains/rust/rustc";
    let mode = OpenMode::new(false, false, false, false, !is_read_only(path));
    let fd = s.open(path, PID, mode).expect("open for reading");
    assert!(s.write(fd, PID, b"over").is_err());
    assert_eq!(s.read(fd, PID, 8).unwrap(), b"elf");
    assert!(OPEN.contains("let read_only = is_read_only(&path);"));
    assert!(OPEN.contains("OpenMode::new(create, exclusive, truncate, append, !read_only)"));
}

#[test]
fn record_on_disk_under_toolchains_is_never_staged() {
    let stage = &PACKAGES[PACKAGES.find("fn stage(").expect("stage")..];
    let skip = stage.find("|| under_toolchains(&name)").expect("skip");
    assert!(skip < stage.find("self.files.push(file)").expect("push"));
    assert!(PACKAGES.contains("use crate::store::toolchains::under as under_toolchains;"));
    let adopt = &PACKAGES[PACKAGES.find("fn adopt_staged(").expect("adopt")..];
    assert!(
        adopt.find("self.stage(").expect("adopt stages") < adopt.find("fn stage(").expect("next")
    );
}

#[test]
fn copy_or_rename_into_or_out_of_toolchains_is_refused() {
    assert!(w(OP_COPY, &two("/work/x", "/toolchains/x")));
    assert!(w(OP_RENAME, &two("/work/x", "/toolchains/x")));
    assert!(w(OP_RENAME, &two("/toolchains/x", "/work/x")));
}

#[test]
fn removing_or_moving_the_root_that_holds_toolchains_is_refused() {
    assert!(w(OP_RMDIR, &pair("/")));
    assert!(w(OP_COPY, &two("/work/x", "/")));
    assert!(w(OP_RENAME, &two("/", "/work/root")));
    assert!(w(OP_RENAME, &two("/work/root", "/")));
}

#[test]
fn paths_beside_toolchains_are_not_held() {
    for path in ["/toolchainsx", "/work/toolchains", "/tmp/toolchains/x"] {
        assert!(!w(OP_MKDIR, &pair(path)), "{path}");
        assert!(!w(OP_OPEN, &open(path, O_CREATE)), "{path}");
    }
    assert!(!w(OP_RMDIR, &pair("/work")));
    assert!(!w(OP_RENAME, &two("/work/a", "/work/b")));
}
