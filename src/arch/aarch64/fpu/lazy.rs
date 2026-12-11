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

//! Lazy FPU traps: on the first FP of a task or SIMD use, enables the unit and loads
//! its saved state; on a trapped SME instruction, opens SME for the task.

use super::current::with_slot;
use super::enable::enable;
use super::restore::restore;
use super::sme_switch::first_use;

pub fn try_enable_for_current_task() -> bool {
    with_slot(|slot| {
        enable();

        // SAFETY: FP and SIMD were enabled just above, so the register loads
        // do not trap, and `slot.ctx` is the saved state of the current task.
        unsafe { restore(&slot.ctx) };
        slot.enabled = true;

        slot.dirty = true;
        true
    })
    .unwrap_or(false)
}

/// The SME instruction of a task trapped with SME shut (EC 0x1D, SMTC 0): open
/// SME for it. False when there is no task, no SME, or a vector length
/// other than the kept one; the caller refuses the instruction.
pub fn try_sme_for_current_task() -> bool {
    super::sme_switch::OFFERED_TO_TASKS && with_slot(first_use).unwrap_or(false)
}
