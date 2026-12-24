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

//! Who reaches a tool tree (store/owned/tool_trees.rs): no owner, and no
//! name held in the registry, decides it. A path in a tool tree is served
//! only to a caller the kernel roots inside that tree, and only inside that
//! root, so a run reaches no other run and a child of a run reaches neither
//! the pack under `<run>/tool/` nor a sibling. The client of the kernel
//! (sender 0) acting for a pid is held to the root of that pid alone. Pure:
//! the caller of this function asks the kernel for the root (root_ask.rs).

use alloc::string::String;

use super::owned::{holds_tool_tree, tool_tree_of};
use super::paths::named;
use super::reach::caller_of;
use super::rooted::inside;
use super::scope::{scope, Scope};
use crate::protocol::OP_RENAME;

/// Whether a request `op` with `payload` (caller pid first) from `sender`
/// names no path in a tool tree its caller may not reach: the sender, or for
/// the kernel client (0) the pid it names (reach.rs `caller_of`), held to the
/// root `root_of` answers for that pid. Pid 0 itself has no root, so a
/// request that acts for no process reaches no tool tree.
pub fn tool_served(
    op: u16,
    payload: &[u8],
    sender: u32,
    normalize: impl Fn(&str) -> Option<String>,
    root_of: impl FnOnce(u32) -> Option<String>,
) -> bool {
    let (named, rest) = match payload.split_first_chunk::<4>() {
        Some((pid, rest)) => (u32::from_le_bytes(*pid), rest),
        None => (sender, &[][..]),
    };
    let caller = caller_of(sender, named);
    tool_reaches(op, rest, normalize, || if caller == 0 { None } else { root_of(caller) })
}

/// Whether a request `op` with payload `rest` (past the caller pid) names no
/// path in a tool tree that its caller may not reach. `root` is the file
/// root of the caller as the kernel answers it, None for a caller held to no
/// root or one it cannot answer for; it is asked only when a path falls in
/// a tool tree. A path that does not normalize is refused, and so is a copy,
/// removal or rename of a path that holds a tool tree, for every caller: a
/// tree can be neither carried away whole nor made by moving a directory
/// into place. An open or truncate of such a path is left to the gates and
/// the store as before: `/tmp`, made at seed as a directory no op may take
/// away, answers EISDIR (store/fdtable/open.rs, truncate.rs).
pub fn tool_reaches(
    op: u16,
    rest: &[u8],
    normalize: impl Fn(&str) -> Option<String>,
    root: impl FnOnce() -> Option<String>,
) -> bool {
    let Some(scope) = scope(op) else { return false };
    let whole = scope == Scope::Subtree || op == OP_RENAME;
    let mut inside_trees: [Option<(&str, String)>; 2] = [None, None];
    for (slot, raw) in inside_trees.iter_mut().zip(named(op, rest)) {
        let Some(raw) = raw else { continue };
        let Some(path) = core::str::from_utf8(raw).ok().and_then(&normalize) else {
            return false;
        };
        if whole && holds_tool_tree(&path) {
            return false;
        }
        *slot = tool_tree_of(&path).map(|tree| (tree, path));
    }
    if inside_trees.iter().all(Option::is_none) {
        return true;
    }
    let Some(root) = root() else { return false };
    inside_trees.iter().flatten().all(|(tree, path)| inside(tree, &root) && inside(&root, path))
}

// The work a starter lays for a root start, the one caller held to no root
// a tool tree with a bundle serves; last so the lines above keep the
// numbers the pages cite.
#[path = "starter_work.rs"]
pub mod starter;
pub use starter::starter_served;
