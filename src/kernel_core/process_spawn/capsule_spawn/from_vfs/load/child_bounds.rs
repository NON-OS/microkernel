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

//! The spawn bounds themselves, with no kernel dependency so a host proof
//! (kernel_proofs spawn_bounds) runs them: how many of a parent's children
//! are alive, how deep a process sits, and when a spawn is refused.
//! child_limits.rs feeds them the process table.

/// Children of one parent alive at once.
pub(crate) const MAX_LIVE_CHILDREN: usize = 64;
/// Children of a tool alive at once (ADR 0006, the root page).
pub(crate) const TOOL_CHILDREN: usize = 4;
/// Ancestors above a new child, counted to the root of the process tree. A
/// terminal's program already sits a few deep, so this leaves the nesting a
/// program's own children may reach at about a dozen.
pub(crate) const MAX_DEPTH: usize = 16;

/// One process as the bounds see it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Seen {
    pub parent: u32,
    /// False for a thread: a program's threads are not its children.
    pub leader: bool,
    /// Ended, as a zombie or terminated: no longer counted against anyone.
    pub ended: bool,
}

/// `parent`'s children alive now. Counted afresh from the processes as they
/// stand, so nothing is held to leak: a child that ends, or whose parent
/// ends first, stops counting the moment the table says so.
pub(crate) fn live_children(all: impl IntoIterator<Item = Seen>, parent: u32) -> usize {
    all.into_iter().filter(|p| p.parent == parent && p.leader && !p.ended).count()
}

/// Ancestors above `pid`, stopping at the root (no parent, parent 0, or a
/// process its own parent) and at MAX_DEPTH, so a loop in the parent links
/// cannot run for ever.
pub(crate) fn depth(parent_of: impl Fn(u32) -> Option<u32>, pid: u32) -> usize {
    let mut at = pid;
    let mut n = 0;
    while n < MAX_DEPTH {
        match parent_of(at) {
            Some(p) if p != 0 && p != at => {
                at = p;
                n += 1;
            }
            _ => break,
        }
    }
    n
}

/// Whether a parent with `live` children alive, sitting `depth` deep, is
/// refused another; a parent that is a `tool` has TOOL_CHILDREN of them.
pub(crate) fn refused(live: usize, depth: usize, tool: bool) -> bool {
    let most = if tool { TOOL_CHILDREN } else { MAX_LIVE_CHILDREN };
    live >= most || depth >= MAX_DEPTH
}
