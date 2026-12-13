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

//! For every list of up to three names drawn from the file service, another
//! service and an empty name, and every answer of `listless_admitted`: a
//! tool namespace passes the peer gate with `vfs_pool` alone, and a
//! namespace with no tool tree is decided as before the rule.

use super::tool_peers::{decide, Peers};
use super::tool_trees::TOOL_TREES;

const NAMES: [&str; 3] = ["vfs_pool", "installer", ""];

fn any_name() -> &'static str {
    let i: usize = kani::any();
    kani::assume(i < NAMES.len());
    NAMES[i]
}

/// A list of up to three names, and its length.
fn any_list() -> ([&'static str; 3], usize) {
    let n: usize = kani::any();
    kani::assume(n <= 3);
    ([any_name(), any_name(), any_name()], n)
}

#[kani::proof]
#[kani::unwind(10)]
fn a_tool_namespace_passes_with_vfs_pool_alone() {
    let (names, n) = any_list();
    let has: bool = kani::any();
    let list = if has { Some(&names[..n]) } else { None };
    let tree = if kani::any() { &TOOL_TREES[0] } else { &TOOL_TREES[1] };
    let decided = decide(Some(tree), list, kani::any());
    let only = has && n == 1 && names[0] == "vfs_pool";
    if only {
        assert!(decided == Peers::Signed(&names[..1]));
    } else {
        assert!(decided == Peers::Tool);
    }
}

#[kani::proof]
#[kani::unwind(10)]
fn a_namespace_with_no_tree_is_decided_as_before() {
    let (names, n) = any_list();
    let has: bool = kani::any();
    let listless: bool = kani::any();
    let list = if has { Some(&names[..n]) } else { None };
    let decided = decide(None, list, listless);
    match list {
        Some(l) => assert!(decided == Peers::Signed(l)),
        None if listless => assert!(decided == Peers::Open),
        None => assert!(decided == Peers::Unlisted),
    }
}
