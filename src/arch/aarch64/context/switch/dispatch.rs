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

//! Switching this CPU to a process: tries a pending first entry, then a saved
//! kernel context, then a saved EL0 frame, and marks it ready if none ran.

use crate::process::core::PROCESS_TABLE;

use super::first_entry::try_first_entry;
use super::kernel_resume::try_resume_kernel;
use super::resume::try_resume;

pub(crate) fn switch_to_user_pcb_aarch64(pid: u32) {
    let pcb = match PROCESS_TABLE.find_by_pid(pid) {
        Some(p) => p,
        None => return,
    };

    // Each path takes the block and drops it before its entry, which never
    // returns; one that enters nothing hands it back (NKA-2026-079).
    let Some(pcb) = try_first_entry(pcb, pid) else { return };
    // A kernel context wins over a user snapshot, which can only be older.
    let Some(pcb) = try_resume_kernel(pcb, pid) else { return };
    let Some(pcb) = try_resume(pcb, pid) else { return };

    pcb.mark_ready();
}
