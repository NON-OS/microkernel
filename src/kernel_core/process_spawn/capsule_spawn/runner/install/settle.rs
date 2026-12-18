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

//! The last step of an install: let the process go, live or dead.
//!
//! A kill may reach the process at any point while its spawn runs. Teardown
//! then drops what the process had published so far, and every later step of
//! the spawn publishes into a zombie: an endpoint under its pid, its place in
//! the run queue, a kernel stack whose top teardown had already taken as
//! zero and so never queued for release. The process was created marked as
//! installing, so finalize leaves it, and its pid, in the table meanwhile
//! (`process/core/installing.rs`).
//!
//! Once everything is published the spawn reads the state. Teardown writes
//! the zombie state before it drops anything, under the same state lock, so
//! either this read sees the zombie and the spawn takes back what came late,
//! or the kill comes after the read and its teardown finds everything the
//! spawn published. Only then is the mark cleared. The inboxes and the
//! attestation record finalize drops in any case, once the mark is gone.

use super::super::super::spec::SpawnError;
use crate::process::core::{installing, ProcessState, PROCESS_TABLE};

/// `outcome` is what the install came to, the late names of an ended
/// process taken back. A step a kill broke failed, and `run` names it
/// `SpawnError::Killed`; a process that ended after every step is the child
/// of its caller all the same. Queued, it can run, exit and be a zombie
/// before this read, so the spawn succeeded and the wait of the parent
/// reads how it ended.
pub(super) fn settle(pid: u32, outcome: Result<u32, SpawnError>) -> Result<u32, SpawnError> {
    if ended(pid) {
        take_back(pid);
    }
    installing::installed(pid);
    outcome
}

/// Whether `pid` is torn down or gone: killed, or ended by its spawn
/// teardown of a failed step.
pub(super) fn ended(pid: u32) -> bool {
    match PROCESS_TABLE.find_by_pid(pid) {
        Some(pcb) => {
            matches!(*pcb.state.lock(), ProcessState::Zombie(_) | ProcessState::Terminated(_))
        }
        None => true,
    }
}

/* What the spawn can publish after teardown ran. Each is a no-op when teardown came last. */
fn take_back(pid: u32) {
    let _ = crate::services::registry::unregister_endpoints_for_pid(pid);
    crate::sched::remove_from_run_queue(pid);
    crate::kernel_core::process_spawn::defer_kernel_stack_release(pid);
    crate::kernel_core::process_spawn::capsule_spawn::launch_trace::on_exit(pid, None);
}
