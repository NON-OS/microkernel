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

//! Access to the FP slot of the running process through its PCB, for the switch,
//! trap and signal paths on this CPU.

use core::sync::atomic::Ordering;

use crate::process::core::{CURRENT_PID, PROCESS_TABLE};

use super::slot::FpSimdSlot;

/// Runs `f` on the FP slot of the running process, with its PCB held alive for
/// the call; none when no process runs (pid 0) or it has no PCB.
pub(super) fn with_slot<R>(f: impl FnOnce(&mut FpSimdSlot) -> R) -> Option<R> {
    let pid = CURRENT_PID.load(Ordering::Acquire);
    if pid == 0 {
        return None;
    }
    let pcb = PROCESS_TABLE.find_by_pid(pid)?;
    // SAFETY: the slot is that of the running process, which only this CPU
    // touches: at switch-out, switch-in, the FP trap and the signal paths,
    // each with interrupts off or inside the trap, and none nested in
    // another, so no other reference to it is live during `f`. `pcb` keeps
    // the memory of the slot alive until `f` returns.
    Some(f(unsafe { &mut *pcb.arch_fpu.slot_ptr() }))
}
