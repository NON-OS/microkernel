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

//! `switch_to_user_pcb_riscv64`: runs a process by first entry or resume,
//! marking it ready again when neither enters.

use crate::process::core::PROCESS_TABLE;

use super::first_entry::try_first_entry;
use super::resume::try_resume;

pub(crate) fn switch_to_user_pcb_riscv64(pid: u32) {
    let pcb = match PROCESS_TABLE.find_by_pid(pid) {
        Some(p) => p,
        None => return,
    };

    // Each path takes the block and drops it before its entry, which never
    // returns; one that enters nothing hands it back (NKA-2026-079).
    let Some(pcb) = try_first_entry(pcb, pid) else { return };
    let Some(pcb) = try_resume(pcb, pid) else { return };

    pcb.mark_ready();
}
