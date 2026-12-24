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

//! Symbolic links. They live apart from `files`, so no code that walks the
//! files can take one for a file. An unrooted link may stand only below
//! /tmp and outside the tool trees, where no owned, guarded or read-only
//! tree lies, so none stands above a tree a gate protects; only the process
//! that made it may read it. A rooted link stands and reads inside the root
//! of its maker, and is read under that root alone (rooted/). Links are
//! never persisted.

use alloc::collections::BTreeMap;
use alloc::string::String;

use super::rooted::Stamp;
use super::types::Store;
use crate::store::owned::tool_tree_of;

// Beside this file, not below it, so the host proofs that mount links.rs
// by path find it too.
#[path = "link_times.rs"]
mod link_times;

/// The most unrooted links the store holds at once, and one process of them.
pub(super) const MAX_LINKS: usize = 1024;
pub(super) const OWNER_LINKS: usize = 128;
/// The longest target, as the longest path a request names.
pub(super) const MAX_TARGET: usize = 255;

/// The links by name, so a walk finds the link at each component in one
/// lookup and not by a scan of every link.
pub(super) type Links = BTreeMap<String, Link>;

pub(super) struct Link {
    pub(super) target: String,
    pub(super) owner: u32,
    /// The root its maker was held to; None for an unrooted maker, whose
    /// link only that pid uses.
    pub(super) stamp: Option<Stamp>,
    /// When it was made, in unix milliseconds, and its inode number.
    pub(super) born: u64,
    /// Its last access and modification, born until utimensat sets them
    /// (link_times.rs); no read moves them.
    pub(super) accessed: u64,
    pub(super) modified: u64,
    pub(super) ino: u64,
}

/// Whether a link may stand at the normalized `path`: strictly below /tmp
/// and outside the tool trees. Each tool tree is a child of /tmp, so no such
/// path holds one either.
pub fn link_place(path: &str) -> bool {
    path.strip_prefix("/tmp/").is_some_and(|rest| !rest.is_empty()) && tool_tree_of(path).is_none()
}

/// Whether `name` is `dir` or lies below it, by whole components.
pub(super) fn at_or_below(name: &str, dir: &str) -> bool {
    name.strip_prefix(dir).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

impl Store {
    /// The target, maker and stamp of the link at `path`, if one stands
    /// there: what the rule of use asks of it (rooted/stamp.rs).
    pub fn link_at(&self, path: &str) -> Option<(&str, u32, Option<&Stamp>)> {
        let link = self.links.get(path)?;
        Some((link.target.as_str(), link.owner, link.stamp.as_ref()))
    }

    /// The target length, the modification, access and birth times, and
    /// the inode number of the link at `path`, as lstat(2) shows them.
    pub fn link_stat(&self, path: &str) -> Option<(u64, [u64; 3], u64)> {
        let l = self.links.get(path)?;
        Some((l.target.len() as u64, [l.modified, l.accessed, l.born], l.ino))
    }

    /// Whether a link at or below `dir` is one `may` refuses, asked with
    /// its stamp and maker: what a rename may not move or replace.
    pub fn foreign_links(&self, dir: &str, may: impl Fn(Option<&Stamp>, u32) -> bool) -> bool {
        self.links.iter().any(|(name, l)| at_or_below(name, dir) && !may(l.stamp.as_ref(), l.owner))
    }

    /// Whether `name`, or any directory above it, is a link: where no file
    /// may be put.
    pub fn link_on_way(&self, name: &str) -> bool {
        let above = name.match_indices('/').skip(1).map(|(at, _)| &name[..at]);
        self.link_at(name).is_some() || above.into_iter().any(|dir| self.link_at(dir).is_some())
    }

    /// Whether a link stands at or below the directory `dir`.
    pub fn links_at_or_below(&self, dir: &str) -> bool {
        self.links.keys().any(|name| at_or_below(name, dir))
    }
}
