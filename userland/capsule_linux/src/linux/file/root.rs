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

//! The subtree the Linux world lives in, and the only name for it.

use alloc::vec::Vec;

// Where the Linux world is kept: the tree of the chosen family. Every path a
// guest sees is relative to it, and it never appears in anything handed
// back to a guest.
use super::family::root as family_root;

/// A path in the store, already confined. Built only from a normalised
/// guest-visible path, by `resolve::key`.
/// `shared` is false for a path in the private directories of the family.
/// The store path, whether it is in the shared tree, and where in it the path
/// the guest sees begins.
pub struct Key(pub(super) Vec<u8>, pub(super) bool, pub(super) usize);

impl Key {
    /// `visible` must be absolute and free of `.` and `..`, which is what
    /// `resolve::visible` guarantees and the only thing that calls this.
    pub(super) fn under_root(visible: &[u8]) -> Key {
        // The packages drive, mounted by vfs at /pkg: the same name for a
        // guest, outside the tree of the family, and never written (may_write).
        if is_pkg(visible) {
            return Key(visible.to_vec(), true, 0);
        }
        // An install has no family, and writes only the shared tree.
        if !super::private::shared_writes_allowed() && super::private::is_private(visible) {
            let home = super::private::in_home(visible).then(super::private::home_root).flatten();
            let mut out = home.unwrap_or_else(super::private::root);
            let at = out.len();
            out.extend_from_slice(visible);
            return Key(out, false, at);
        }
        let root = family_root();
        let mut out = Vec::with_capacity(root.len() + visible.len());
        out.extend_from_slice(root);
        /*
         * The root of the guest is the store `/linux`, not `/linux/`: a trailing
         * separator makes every listing prefix wrong by one byte and every
         * child look like a sibling of itself.
         */
        let at = out.len();
        if visible != b"/" {
            out.extend_from_slice(visible);
        }
        Key(out, true, at)
    }

    /// `visible`, absolute and free of `.` and `..`, in the shared tree
    /// `tree` of a family this process may not have chosen (family.rs
    /// places): only to ask the store whether a file is there.
    pub(super) fn in_tree(tree: &[u8], visible: &[u8]) -> Key {
        let mut out = Vec::with_capacity(tree.len() + visible.len());
        out.extend_from_slice(tree);
        let at = out.len();
        if visible != b"/" {
            out.extend_from_slice(visible);
        }
        Key(out, true, at)
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

/// `/pkg` or a path under it: the packages drive (docs/userland/package-drive).
pub fn is_pkg(visible: &[u8]) -> bool {
    visible == b"/pkg" || visible.starts_with(b"/pkg/")
}
