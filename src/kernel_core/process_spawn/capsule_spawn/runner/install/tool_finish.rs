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

//! The tool mark of a start (ADR 0006, the run page): for a start of a
//! registered tool, the root of its run, `tool` and `started_by`, written
//! after the gate record and before the pid is queued (install.rs), and
//! never cleared. The one writer of either field; a thread copies them
//! (pcb_hold.rs). The tool is not a local build: its peers are those of its
//! signed manifest, `vfs_pool` alone (tool_peers.rs).

use core::sync::atomic::{AtomicU64, Ordering};
use spin::Once;

use super::super::start::Start;
use crate::security::local_build::tool_trees::run_root;

/// The word of this boot, drawn at its first tool start, so no run is named
/// as a run of another boot.
static BOOT: Once<u64> = Once::new();
/// The tool starts of this boot, so no two runs share a root.
static RUNS: AtomicU64 = AtomicU64::new(0);

/// Root `pid` at a fresh run of its tree and mark it a tool started by
/// whom the start names. A start that is no tool writes nothing.
pub(super) fn mark(start: &Start, pid: u32) {
    let Some(tool) = &start.tool else { return };
    let boot = *BOOT.call_once(|| crate::crypto::rng::random_u64());
    let n = RUNS.fetch_add(1, Ordering::Relaxed);
    let Some(p) = crate::process::PROCESS_TABLE.find_by_pid(pid) else { return };
    *p.hold.file_root.lock() = Some(run_root(tool.tree.tree, boot, n));
    *p.hold.started_by.lock() = Some(tool.started_by);
    p.hold.tool.store(true, Ordering::Release);
}
