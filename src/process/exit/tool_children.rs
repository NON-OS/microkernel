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

//! The children of a tool end with it, none given to pid 1 (ADR 0006, the
//! tool children page): a build script or macro process left by a tool that
//! failed would go on with its caps, unread.

use alloc::{sync::Arc, vec::Vec};

use crate::process::core::{Pid, ProcessState, PROCESS_TABLE};
use crate::process::nonos_core::ProcessControlBlock;
use crate::process::signal::SIGKILL;

/// The status a child of a dead tool ends with: killed, as by SIGKILL.
const ENDED_WITH_TOOL: i32 = 128 + SIGKILL as i32;

/// The children of the leader `pcb` outside its group, when `tool` was read
/// from its record before the zombie store. A thread of the tool is in its
/// group and is never listed. Taken before the finalize is queued: the
/// finalize gives every child to pid 1, so a list taken after it may be empty.
pub(super) fn list(pcb: &ProcessControlBlock, tool: bool) -> Vec<Arc<ProcessControlBlock>> {
    if !tool || pcb.thread_group_id() != pcb.pid {
        return Vec::new();
    }
    let mut children = PROCESS_TABLE.get_children_of(pcb.pid);
    children.retain(|c| c.thread_group_id() != pcb.pid);
    children
}

/// Ends each listed child by its record, never by its pid, and only while
/// its parent is still `tool`. A record leaves the table only through the
/// finalize of a teardown that claimed it, and `terminate_process` stores
/// `Terminated` before it removes it: a listed record whose pid is used
/// again reads dead or claimed, and `end_record` returns before any step
/// keyed by pid. None is retained: no parent is left to drain it.
pub(super) fn end(tool: Pid, children: Vec<Arc<ProcessControlBlock>>) {
    for child in children {
        if child.parent_pid() != tool {
            continue;
        }
        // Dead already, its teardown found nothing to end: its group, if
        // any thread of it runs on, is flagged instead.
        let dead =
            matches!(*child.state.lock(), ProcessState::Zombie(_) | ProcessState::Terminated(_));
        super::teardown::end_record(&child, ENDED_WITH_TOOL, true, false);
        if dead {
            crate::process::core::ending::flag_orphan(&child);
        }
    }
}
