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

//! How far one program may go starting others: a bounded number of live
//! children at once, and a bounded ancestry, so a program that spawns in a
//! loop or recursively exhausts its own allowance and not the machine's
//! process table. A tool has a smaller allowance: its own, read of the pid
//! counted.

use super::super::error::LoadError;
use super::child_bounds::{self, Seen};
use crate::process::{ProcessState, PROCESS_TABLE};

pub(super) fn check(parent: u32) -> Result<(), LoadError> {
    let seen = PROCESS_TABLE
        .get_children_of(parent)
        .iter()
        .map(|c| Seen {
            parent,
            leader: c.tgid.load(core::sync::atomic::Ordering::Relaxed) == c.pid,
            ended: matches!(*c.state.lock(), ProcessState::Zombie(_) | ProcessState::Terminated(_)),
        })
        .collect::<alloc::vec::Vec<_>>();
    let live = child_bounds::live_children(seen, parent);
    let depth = child_bounds::depth(crate::process::get_parent_pid, parent);
    // The tool mark of the pid counted, the attributed parent, never the caller.
    let tool = crate::process::tool(parent);
    if child_bounds::refused(live, depth, tool) {
        let line = alloc::format!(
            "[SPAWN-LIMIT] parent pid={parent} tool={tool} live children={live} depth={depth} \
             refused"
        );
        crate::sys::serial::println(line.as_bytes());
        return Err(LoadError::Limit);
    }
    Ok(())
}
