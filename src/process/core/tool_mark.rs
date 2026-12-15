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

//! The predicates of a start (pcb_hold.rs), read from the process table. A
//! pid with no live record answers the stricter way: rooted, no tool,
//! started by no one, and of a tool namespace.

use alloc::sync::Arc;
use core::sync::atomic::Ordering;

use super::pcb::ProcessControlBlock;
use super::pcb_hold::rooted_by;
use super::{current_pid, file_root, ProcessState, PROCESS_TABLE};
use crate::security::local_build::holder_kind::HolderKind;
use crate::security::local_build::start_rule::StartedBy;
use crate::security::local_build::tool_trees::ToolTree;

/// The record of `pid` while it lives. A process that has ended has no
/// record here: its pid is on its way to being that of someone else.
pub(super) fn live(pid: u32) -> Option<Arc<ProcessControlBlock>> {
    let p = PROCESS_TABLE.find_by_pid(pid)?;
    if matches!(*p.state.lock(), ProcessState::Zombie(_) | ProcessState::Terminated(_)) {
        return None;
    }
    Some(p)
}

/// Whether `pid` is held to a file root of its own, or has no live record.
pub fn rooted(pid: u32) -> bool {
    rooted_by(&file_root(pid))
}

/// Whether the calling thread is rooted. A caller with no pid reads as
/// rooted: the answer may only ever be the stricter one.
pub fn current_is_rooted() -> bool {
    current_pid().map_or(true, rooted)
}

/// Whether `pid` carries the tool mark; false for a pid with no live record.
pub fn tool(pid: u32) -> bool {
    live(pid).is_some_and(|p| p.hold.tool.load(Ordering::Acquire))
}

/// Who started the tool `pid`; None for any other pid, or one not live.
pub fn started_by(pid: u32) -> Option<StartedBy> {
    live(pid).and_then(|p| *p.hold.started_by.lock())
}

/// The tool tree the install of `pid` recorded from its signed namespace;
/// None for any other pid, or one not live.
pub fn tool_tree(pid: u32) -> Option<&'static ToolTree> {
    live(pid).and_then(|p| *p.hold.tool_tree.lock())
}

/// The spawn site that installed `pid` with LocalSign; None for a process
/// installed with no holder, or one not live. Asked of a process, never a
/// thread: a thread holds none (pcb_hold.rs).
pub fn sign_holder(pid: u32) -> Option<HolderKind> {
    live(pid).and_then(|p| p.hold.holder_kind())
}

/// Whether the signed namespace of `pid` is that of a tool; true for a pid
/// with no live record.
pub fn tool_namespace(pid: u32) -> bool {
    live(pid).map_or(true, |p| p.hold.tool_namespace.load(Ordering::Acquire))
}

/// Write whether the signed namespace of `pid` is that of a tool, by each
/// install path before the pid is queued (preflighted.rs, copy.rs,
/// local_finish.rs). A pid gone has no record to write.
pub fn mark_tool_namespace(pid: u32, on: bool) {
    if let Some(p) = PROCESS_TABLE.find_by_pid(pid) {
        p.hold.set_tool_namespace(on);
    }
}
