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

//! The record of a start, held in each process control block (pcb.rs): the
//! local-build mark, the file root, the tool mark and who started the tool.
//! Every field is set once, before the pid is queued, and never cleared. A
//! thread copies every field from its process before it is published.

use alloc::string::String;
use core::sync::atomic::{AtomicBool, Ordering};
use spin::Mutex;

use crate::security::local_build::start_rule::StartedBy;

pub struct LocalHold {
    /// A program this machine built, started on its LocalSign tag
    /// (security::local_build::rules): held to the local-build peer list.
    pub local_build: AtomicBool,
    /// The one directory tree the file service lets this process reach, or
    /// None for the store as a whole; only ever narrower than the parent.
    pub file_root: Mutex<Option<String>>,
    /// A registered tool, rooted at a run of its tree; written by the
    /// install of a tool start alone (runner/install/tool_finish.rs).
    pub tool: AtomicBool,
    /// Who asked for the tool start, None for any other process.
    pub started_by: Mutex<Option<StartedBy>>,
}

impl LocalHold {
    /// The record of a process before admission: no mark and no root.
    pub const fn unmarked() -> Self {
        Self {
            local_build: AtomicBool::new(false),
            file_root: Mutex::new(None),
            tool: AtomicBool::new(false),
            started_by: Mutex::new(None),
        }
    }

    /// Copy every field of the record of `parent`, for a thread of it, before
    /// the thread is published.
    pub fn inherit_from(&self, parent: &LocalHold) {
        self.local_build.store(parent.local_build.load(Ordering::Acquire), Ordering::Release);
        *self.file_root.lock() = parent.file_root.lock().clone();
        self.tool.store(parent.tool.load(Ordering::Acquire), Ordering::Release);
        *self.started_by.lock() = *parent.started_by.lock();
    }
}

/// Whether a file root, as `file_root` answers it, holds its process to a
/// tree: a root of its own, or no live record at all. Only the whole store,
/// `Some(None)`, reads as unrooted.
pub fn rooted_by(root: &Option<Option<String>>) -> bool {
    !matches!(root, Some(None))
}
