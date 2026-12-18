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

//! Init ends each group flagged to end (`process/core/ending.rs`), by the
//! record it read, the members first and the leader last, so the leader of
//! a tool runs the rule for its children once.

use crate::process::core::ending::{begin_scan, forget, is_ending};
use crate::process::core::{ProcessState, PROCESS_TABLE};

/// The status of a group whose thread could not be entered, as the
/// Terminated(-1) it replaces gave the wait of the parent.
const ENTRY_FAILED: i32 = -1;

/// Called from the loop of init alone: it allocates and takes state locks.
/// True when a record was flagged since the last pass, which raised init.
pub(crate) fn end_flagged() -> bool {
    if !begin_scan() {
        return false;
    }
    let flagged: alloc::vec::Vec<_> =
        PROCESS_TABLE.get_all_processes().into_iter().filter(|p| is_ending(p)).collect();
    let (leaders, members): (alloc::vec::Vec<_>, alloc::vec::Vec<_>) =
        flagged.into_iter().partition(|p| p.pid == p.thread_group_id());
    for pcb in members.iter().chain(leaders.iter()) {
        // Kept for a parent to drain, and none for an orphan of a tool.
        let keep = pcb.parent_pid() != 0;
        super::teardown::end_record(pcb, ENTRY_FAILED, true, keep);
        // A record left Terminated with its tables loaded has no finalize to
        // take it out of the count (`entered.rs`, `mark_failed_on_tables`).
        // Read after the teardown, which returns at once for such a record.
        if matches!(*pcb.state.lock(), ProcessState::Terminated(_)) {
            forget(pcb);
        }
    }
    true
}
