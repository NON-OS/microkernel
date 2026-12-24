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

//! What a caller held to a file root reaches: a program this machine built
//! (the kernel's security::local_build), started by its parent below one
//! tree. Pure, so the host proofs walk every case.
//!
//! The root narrows and never grants: the FileSystem check and the guard
//! (reach.rs) still run first, so a guarded tree stays refused inside a root.
//! Each path is normalized as its handler will (handlers/path), and both of
//! a rename's or a copy's. The ops it may make are listed here, so an op
//! added to the protocol is refused to a rooted caller until someone says
//! here what it reaches: nothing that walks the whole store, installs or
//! removes a package, or reads the recent-files journal.

use alloc::string::String;

use super::paths::named;
// Which ops a rooted caller may make, and how many paths each names.
#[path = "rooted_ops.rs"]
mod ops;
pub use ops::rooted_op;

/// Whether the normalized `path` lies at or below the normalized `root`,
/// component by component: `/ws/a` holds `/ws/a/b`, not `/ws/ab`. The
/// kernel's local_build::rules::inside_root, which fs_proofs holds this to.
pub fn inside(root: &str, path: &str) -> bool {
    if root == "/" {
        return path.starts_with('/');
    }
    match path.strip_prefix(root) {
        Some(rest) => rest.is_empty() || rest.starts_with('/'),
        None => false,
    }
}

/// Whether a caller held to `root` may make request `op` with payload `rest`
/// (past the caller pid): an op it may make, every path it must name
/// present, and each normalized inside the root.
pub fn within(
    op: u16,
    rest: &[u8],
    root: &str,
    normalize: impl Fn(&str) -> Option<String>,
) -> bool {
    if !rooted_op(op) {
        return false;
    }
    let paths = named(op, rest);
    let want = ops::paths_named(op);
    if paths.iter().filter(|p| p.is_some()).count() != want {
        return false;
    }
    paths.iter().flatten().all(|raw| {
        let path = core::str::from_utf8(raw).ok().and_then(&normalize);
        path.is_some_and(|p| inside(root, &p))
    })
}

// What a run of a tree with a bundle reaches beside its root, last so the
// lines above keep the numbers the pages cite.
#[path = "own_toolchain.rs"]
pub mod own;
pub use own::own_toolchain;
