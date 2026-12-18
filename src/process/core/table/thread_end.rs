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

//! A thread published but never started, ended there. Its process may
//! have been killed while it was built: that kill either saw it in the table
//! and counted it, or it sees the process dead here and ends at once, so it
//! never runs on tables whose devices the kill already gave back.

use core::sync::atomic::{fence, Ordering};

use super::super::ending::is_ending;
use super::super::types::{Pid, ProcessState};
use super::types::PROCESS_TABLE;
use crate::process::nonos_core::ProcessControlBlock;
use crate::syscall::microkernel::errnos::ERRNO_NOMEM;

/// End a thread that was published but cannot run, and pass on why.
pub(super) fn unstarted(tid: Pid, why: &'static str) -> &'static str {
    crate::process::exit::teardown(tid, ERRNO_NOMEM as i32, false);
    why
}

/// Whether the process of `parent`, the creator, ended or is being ended.
/// Read after the insert: a group flagged after this read finds the new
/// thread in the table (`core/ending.rs`, the fence of `flag_group`). The
/// leader is flagged first; with the leader reaped, the creator is flagged
/// in the same walk that would find the thread, which holds the table lock
/// the insert takes (`ProcessTable::each`).
pub(super) fn parent_ended(parent: &ProcessControlBlock) -> bool {
    fence(Ordering::SeqCst);
    let leader = PROCESS_TABLE.find_by_pid(parent.thread_group_id());
    if is_ending(parent) || leader.is_some_and(|l| is_ending(&l)) {
        return true;
    }
    matches!(*parent.state.lock(), ProcessState::Zombie(_) | ProcessState::Terminated(_))
}
