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

//! How the target of a rooted link is read: against the directory the link
//! stands in, with every step at or below the root and in no hidden tree
//! that does not hold it. Refused, never clamped: a reading clamped at the
//! root would name a path the maker did not.

use alloc::string::String;

use super::place::{hidden_trees, in_other_tree};
use super::stamp::{under, Stamp};

impl Stamp {
    /// Where the link at the normalized `path` naming `target` leads, read
    /// under this stamp against the hidden trees of today, or None for a
    /// reading that leaves the stamp: what the walk follows a stamped link to.
    pub fn lead(&self, path: &str, target: &str) -> Option<String> {
        fold_within(self, parent_of(path), target, hidden_trees())
    }
}

/// The directory the normalized `path` stands in.
pub(in super::super) fn parent_of(path: &str) -> &str {
    match path.rsplit_once('/') {
        Some(("", _)) | None => "/",
        Some((parent, _)) => parent,
    }
}

/// Where `text` leads from the directory `base`, read under `root`, or
/// None when any step leaves the root or enters a tree of `trees` that
/// does not hold it. An absolute text must spell the root byte for byte,
/// so no other spelling of a path names it.
pub fn fold_within<'a>(
    root: &Stamp,
    base: &str,
    text: &str,
    trees: impl Iterator<Item = &'a str> + Clone,
) -> Option<String> {
    let r = root.as_str();
    if !under(r, base) {
        return None;
    }
    let (mut at, rest) = match text.strip_prefix('/') {
        None => (String::from(base), text),
        Some(_) if r == "/" => (String::from("/"), text),
        Some(_) => {
            let rest = text.strip_prefix(r)?;
            if !(rest.is_empty() || rest.starts_with('/')) {
                return None;
            }
            (String::from(r), rest)
        }
    };
    for part in rest.split('/') {
        match part {
            "" | "." => {}
            ".." if at == r => return None,
            ".." => {
                let cut = parent_of(&at).len();
                at.truncate(cut);
            }
            name => {
                if at != "/" {
                    at.push('/');
                }
                at.push_str(name);
                if in_other_tree(r, &at, trees.clone()) {
                    return None;
                }
            }
        }
    }
    under(r, &at).then_some(at)
}
