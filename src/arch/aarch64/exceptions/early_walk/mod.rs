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

//! An access that faulted on a page another CPU had just mapped.
//!
//! The CPU that maps a page over an invalid entry completes the write with a
//! DSB. That alone does not hold for the walks of another CPU: without
//! FEAT_ETS2 an access there can take a translation fault from a walk made
//! before the write, though the access comes after the write, until
//! that CPU has synchronized its context (Arm ARM DDI 0487, the rules on
//! translation table updates and FEAT_ETS2). So the walker is asked once more
//! before a kernel fault stops the machine or a user fault ends the process.

mod count;
mod rule;
mod seen;

use crate::arch::aarch64::cpu::{cpu_id, instruction_barrier};
use crate::arch::aarch64::mmu::translation::{
    read_par, translate_stage1_read, translate_stage1_write, translate_user_read,
    translate_user_write, write_par, TranslationFault,
};
use crate::arch::aarch64::timer::current_time_us;

use super::ExceptionFrame;
pub(crate) use count::say_run_again;
use rule::Access;

/// Whether the translation `frame` faulted for is there now, so the
/// instruction can run again. No lock is taken, nothing is printed, and
/// PAR_EL1 is left as it was for an AT this exception came in between.
///
/// Interrupts stay masked, as the exception entry left them, so nothing of
/// this CPU comes between the question to the walker and its answer, and
/// TTBR0 is still that of the thread that faulted.
pub(super) fn is_over(frame: &ExceptionFrame) -> bool {
    let Some(access) = rule::asks(frame.esr, frame.far) else { return false };
    let par = read_par();
    instruction_barrier();
    let found = match access {
        Access::Read => translate_stage1_read(frame.far).is_ok(),
        Access::Write => translate_stage1_write(frame.far).is_ok(),
        Access::UserRead => is_there(translate_user_read(frame.far)),
        Access::UserWrite => is_there(translate_user_write(frame.far)),
    };
    write_par(par);
    found && may_go_back(frame)
}

/// A page EL0 may not use this way is there too. Running the instruction
/// again finds that, and says so as the permission fault it is.
fn is_there(walk: Result<u64, TranslationFault>) -> bool {
    walk.map_or_else(|fault| fault.is_permission_fault(), |_| true)
}

/// Not for ever: the walker may find what the access does not.
fn may_go_back(frame: &ExceptionFrame) -> bool {
    let Some(slot) = seen::of(cpu_id()) else { return false };
    let next = rule::again(slot.read(), frame.far, frame.elr, current_time_us());
    slot.write(next.unwrap_or_default());
    if next.is_some() {
        count::note(cpu_id());
    }
    next.is_some()
}
