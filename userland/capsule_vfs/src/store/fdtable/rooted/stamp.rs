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

//! The stamp of a link: the root its maker was held to, the reading of
//! "at or below" by whole components that every rooted rule asks, and who
//! may use or look at a link (the use page).

use alloc::string::String;

use super::super::caller_root::CallerRoot;

/// The root a rooted link records. Only a normalized absolute path is
/// kept, so a byte compare of two stamps, or of a stamp and a path, is a
/// compare of the trees they name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stamp(String);

impl Stamp {
    /// The stamp of `root`, or None for a root that is not normalized: a
    /// root the store cannot read as a tree holds no link.
    pub fn new(root: &str) -> Option<Stamp> {
        let parts_ok = |rest: &str| rest.split('/').all(|c| !matches!(c, "" | "." | ".."));
        let normal = root == "/" || root.strip_prefix('/').is_some_and(parts_ok);
        (normal && !root.contains('\0')).then(|| Stamp(String::from(root)))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Whether the normalized `path` is `root` or lies below it, by whole
/// components; `/` holds every absolute path (fs_gate rooted.rs `inside`).
pub(super) fn under(root: &str, path: &str) -> bool {
    if root == "/" {
        return path.starts_with('/');
    }
    path.strip_prefix(root).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// Whether the normalized `path` lies strictly below `root`.
pub(super) fn strictly_under(root: &str, path: &str) -> bool {
    path != root && under(root, path)
}

impl CallerRoot {
    /// Whether `caller`, held to this root, may use the link of `owner`
    /// with `stamp`: follow it, read its text or move it. A stamped link
    /// only under exactly its stamp, so no text a caller is handed or folds
    /// was made under another root; an unstamped one only by its unrooted
    /// maker. The walk and the store ask this one rule.
    pub fn may_use(&self, stamp: Option<&Stamp>, owner: u32, caller: u32) -> bool {
        match (stamp, self) {
            (None, CallerRoot::Unrooted) => owner == caller,
            (Some(stamp), CallerRoot::Rooted(root)) => stamp.as_str() == root,
            (None, CallerRoot::Rooted(_) | CallerRoot::Kernel | CallerRoot::Unknown) => false,
            (Some(_), CallerRoot::Unrooted | CallerRoot::Kernel | CallerRoot::Unknown) => false,
        }
    }

    /// Whether it may look at that link with a stat that does not follow,
    /// which tells its length and never its text: a user of it, or a root
    /// that holds its stamp, so the runner of a run sees the links of its
    /// children and removes them.
    pub fn may_look(&self, stamp: Option<&Stamp>, owner: u32, caller: u32) -> bool {
        let holds = match (stamp, self) {
            (Some(stamp), CallerRoot::Rooted(root)) => under(root, stamp.as_str()),
            (None, _)
            | (Some(_), CallerRoot::Unrooted | CallerRoot::Kernel | CallerRoot::Unknown) => false,
        };
        holds || self.may_use(stamp, owner, caller)
    }
}
