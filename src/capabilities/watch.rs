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
//! Read-only views of the capability core for the checks of the kernel: who
//! is in a process, and whether one of its threads is inside an endpoint
//! call. Each takes the lock of the core for one read.

use alloc::vec::Vec;

use super::core::Pid;
use super::held::with;

/// The pids of the process whose table is at `pid` still running, the
/// leader first; empty when no table is open there.
pub fn members(pid: Pid) -> Vec<Pid> {
    with(|h| {
        let live = h.tables.get(pid as usize).is_some_and(|t| t.live);
        if live { h.members[pid as usize].clone() } else { Vec::new() }
    })
    .unwrap_or_default()
}

/// Whether a thread of the process at `pid` is inside an endpoint call.
pub fn in_call(pid: Pid) -> bool {
    with(|h| {
        let live = h.tables.get(pid as usize).is_some_and(|t| t.live);
        live && h.members[pid as usize].iter().any(|&t| h.waits.thread(t).is_some())
    })
    .unwrap_or(false)
}
