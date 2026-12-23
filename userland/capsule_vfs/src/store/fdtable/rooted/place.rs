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

//! Where a rooted link may stand (the place page, rules 2 to 4), and the
//! clause of rule 4 that binds every link: no place that holds a hidden
//! tree below it.

use super::super::links::link_place;
use super::stamp::{strictly_under, under, Stamp};
use crate::store::guarded::GUARDED;
use crate::store::owned::{OWNED, TOOL_TREES};

/// Every tree a walk hides unless it starts inside (owned lookup.rs
/// `hidden`): the guarded, owned and tool trees.
pub fn hidden_trees() -> impl Iterator<Item = &'static str> + Clone {
    let owned = OWNED.iter().map(|t| t.path);
    GUARDED.iter().copied().chain(owned).chain(TOOL_TREES.iter().copied())
}

/// Whether one of `trees` lies strictly below the normalized `path`: a
/// link there would stand above a tree a gate protects.
pub fn place_holds_hidden<'a>(path: &str, mut trees: impl Iterator<Item = &'a str>) -> bool {
    trees.any(|tree| strictly_under(path, tree))
}

/// Whether `path` lies in one of `trees` that does not hold `root`.
pub(super) fn in_other_tree<'a>(
    root: &str,
    path: &str,
    mut trees: impl Iterator<Item = &'a str>,
) -> bool {
    trees.any(|tree| under(tree, path) && !under(tree, root))
}

/// Whether a caller held to `root` may set a link at the normalized `path`,
/// `trees` the hidden trees: strictly below the root, so the root stays a
/// directory; strictly below /tmp/; in no tree that does not hold the
/// root; and above no tree. A root in a tool tree must lie in one run of
/// it, since a link at the tree itself would stand above every run and
/// count against none.
pub fn rooted_place<'a>(
    root: &Stamp,
    path: &str,
    trees: impl Iterator<Item = &'a str> + Clone,
) -> bool {
    let r = root.as_str();
    let tree_alone = TOOL_TREES.contains(&r);
    strictly_under(r, path)
        && strictly_under("/tmp", path)
        && !tree_alone
        && !in_other_tree(r, path, trees.clone())
        && !place_holds_hidden(path, trees)
}

/// Whether a link stamped `stamp` may stand at `path`: `rooted_place` for
/// a rooted link; for an unrooted one `link_place`, as before roots, and
/// above no tree.
pub(in super::super) fn may_stand<'a>(
    stamp: Option<&Stamp>,
    path: &str,
    trees: impl Iterator<Item = &'a str> + Clone,
) -> bool {
    match stamp {
        None => link_place(path) && !place_holds_hidden(path, trees),
        Some(root) => rooted_place(root, path, trees),
    }
}
