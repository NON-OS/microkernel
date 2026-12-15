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
//! local-build mark, the file root, the tool mark, who started the tool,
//! its tool tree, whether its namespace is that of a tool and the spawn
//! site that holds LocalSign. Every field is set once, before the pid is
//! queued, and never cleared. A thread copies every field from its process before it is
//! published, save `sign_holder`, which a thread never holds: a reader asks
//! the record of the process.

use alloc::string::String;
use core::sync::atomic::{AtomicBool, Ordering};
use spin::Mutex;

use crate::security::local_build::holder_kind::HolderKind;
use crate::security::local_build::start_rule::StartedBy;
use crate::security::local_build::tool_trees::ToolTree;
use crate::userspace::sign_holder::LocalSignHolder;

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
    /// The tool tree of the signed namespace the install verified, the tree
    /// the run was rooted in; None for any other process.
    pub tool_tree: Mutex<Option<&'static ToolTree>>,
    /// The signed namespace is that of a tool (security::local_build::
    /// sign_mask): written by every install path before the queue.
    pub tool_namespace: AtomicBool,
    /// The spawn site that installed this process with LocalSign. Private:
    /// `record_holder`, given the token, writes it and `holder_kind` reads
    /// it, so no code moves a held kind from one record to another.
    sign_holder: Mutex<Option<HeldSign>>,
}

/// The kind of a `LocalSignHolder`, as the record keeps it. Private to this
/// file, neither `Clone` nor `Copy`, and built by `record_holder` alone.
struct HeldSign {
    kind: HolderKind,
}

impl LocalHold {
    /// The record of a process before admission: no mark and no root.
    pub const fn unmarked() -> Self {
        Self {
            local_build: AtomicBool::new(false),
            file_root: Mutex::new(None),
            tool: AtomicBool::new(false),
            started_by: Mutex::new(None),
            tool_tree: Mutex::new(None),
            tool_namespace: AtomicBool::new(false),
            sign_holder: Mutex::new(None),
        }
    }

    /// Copy every field of the record of `parent` save the holder, for a
    /// thread of it, before the thread is published.
    pub fn inherit_from(&self, parent: &LocalHold) {
        self.local_build.store(parent.local_build.load(Ordering::Acquire), Ordering::Release);
        *self.file_root.lock() = parent.file_root.lock().clone();
        self.tool.store(parent.tool.load(Ordering::Acquire), Ordering::Release);
        *self.started_by.lock() = *parent.started_by.lock();
        *self.tool_tree.lock() = *parent.tool_tree.lock();
        self.tool_namespace.store(parent.tool_namespace.load(Ordering::Acquire), Ordering::Release);
    }

    /// Write whether the signed namespace is that of a tool: the one writer,
    /// which each install path reaches through `mark_tool_namespace`.
    pub fn set_tool_namespace(&self, on: bool) {
        self.tool_namespace.store(on, Ordering::Release);
    }

    /// Record the kind of `holder` for the process it installs: the one
    /// writer of `sign_holder`, called by install alone (tool_finish.rs).
    pub(crate) fn record_holder(&self, holder: &LocalSignHolder) {
        *self.sign_holder.lock() = Some(HeldSign { kind: holder.kind() });
    }

    /// The spawn site that installed this process with LocalSign, or None.
    pub fn holder_kind(&self) -> Option<HolderKind> {
        self.sign_holder.lock().as_ref().map(|h| h.kind)
    }
}

/// Whether a file root, as `file_root` answers it, holds its process to a
/// tree: a root of its own, or no live record at all. Only the whole store,
/// `Some(None)`, reads as unrooted.
pub fn rooted_by(root: &Option<Option<String>>) -> bool {
    !matches!(root, Some(None))
}
