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

//! The local-build mark and file root of a process (process::core::pcb):
//! read, set once by the spawn path, and handed on to each thread.

use alloc::string::String;
use core::sync::atomic::Ordering;

use super::pcb::ProcessControlBlock;
use super::{current_pid, ProcessState, PROCESS_TABLE};

/// Whether `pid` is a program this machine built, held to the local-build
/// peer list (process::core::pcb). A pid with no record reads as held: the
/// answer may only ever be the stricter one.
pub fn is_local_build(pid: u32) -> bool {
    PROCESS_TABLE.find_by_pid(pid).map_or(true, |p| p.local_build.load(Ordering::Acquire))
}

/// Whether the calling thread is a program this machine built. A caller with
/// no pid reads as one: the answer may only ever be the stricter one.
pub fn current_is_local_build() -> bool {
    current_pid().map_or(true, is_local_build)
}

/// `pid` file root: Some(None) for the whole store, Some(Some(root)) for a
/// process held to one, None when there is no such process, which the file
/// service refuses rather than reads as unrooted. A process that has ended
/// has no root either: its pid is on its way to being that of someone else.
pub fn file_root(pid: u32) -> Option<Option<String>> {
    let p = PROCESS_TABLE.find_by_pid(pid)?;
    if matches!(*p.state.lock(), ProcessState::Zombie(_) | ProcessState::Terminated(_)) {
        return None;
    }
    let root = p.file_root.lock().clone();
    Some(root)
}

/// Hold `pid` to the local-build peer list and to `root`. Only the spawn
/// path calls this, before the process is queued, and nothing clears it.
pub fn mark_local_build(pid: u32, root: Option<String>) {
    if let Some(p) = PROCESS_TABLE.find_by_pid(pid) {
        *p.file_root.lock() = root;
        p.local_build.store(true, Ordering::Release);
    }
}

/// A program this machine built stays held to its peer list and its file
/// root on every thread: both are copied before the thread is published,
/// and both were set before the first instruction of the process, so no thread
/// it makes can see them unset.
pub(super) fn inherit(thread: &ProcessControlBlock, parent: &ProcessControlBlock) {
    thread.local_build.store(parent.local_build.load(Ordering::Acquire), Ordering::Release);
    *thread.file_root.lock() = parent.file_root.lock().clone();
    *thread.ipc_peers.lock() = parent.ipc_peers.lock().clone();
}

/// Hold `pid` to the services its signed manifest names (INT-2026-001).
/// Only the spawn path calls this, before the process first runs.
pub fn set_ipc_peers(pid: u32, peers: alloc::sync::Arc<[String]>) {
    if let Some(p) = PROCESS_TABLE.find_by_pid(pid) {
        *p.ipc_peers.lock() = Some(peers);
    }
}

/// The signed peer list `pid` is held to, or None when it has none.
pub fn ipc_peers_of(pid: u32) -> Option<alloc::sync::Arc<[String]>> {
    PROCESS_TABLE.find_by_pid(pid).and_then(|p| p.ipc_peers.lock().clone())
}
