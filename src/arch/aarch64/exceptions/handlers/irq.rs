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

//! IRQ entries from EL1 and EL0: acknowledge at the interrupt controller, run
//! the handler of the line, complete it, and do the extra work of the preemption tick.

use crate::arch::aarch64::context::save_user_frame;
use crate::arch::aarch64::exceptions::frame::ExceptionFrame;
use crate::arch::aarch64::interrupt_controller::entry::{self, Taken};
use crate::arch::aarch64::interrupt_controller::lines;

use super::fatal::fatal_interrupt;
use crate::arch::aarch64::timer::is_preemption_tick;

/// # Safety
/// Called only by the EL1 vector entry, with `frame` the frame it just saved
/// on the stack of this CPU, live and unaliased until this returns.
#[no_mangle]
pub(crate) unsafe extern "C" fn aarch64_exc_irq_current(frame: *mut ExceptionFrame) {
    // SAFETY: the frame of the vector entry, live and unaliased (this fn contract).
    let frame = unsafe { &*frame };
    handle(frame, b"IRQ EL1", false);
}

/// # Safety
/// Called only by the EL1 vector entry, with `frame` the frame it just saved
/// on the stack of this CPU, live and unaliased until this returns.
#[no_mangle]
pub(crate) unsafe extern "C" fn aarch64_exc_irq_lower(frame: *mut ExceptionFrame) {
    // SAFETY: vectors.S passes the frame it saved on this kernel stack and
    // restores EL0 from it once this returns; nothing else holds it.
    let frame = unsafe { &mut *frame };

    save_user_frame(frame);
    if handle(frame, b"IRQ EL0", true) {
        // A guest its supervisor marked stops here, after the tick, as on
        // x86_64 (process::foreign::on_user_tick).
        // SAFETY: aarch64 passes no FPU area, and `frame` is the one restored
        // to EL0 when this returns.
        unsafe { crate::process::foreign::on_user_tick(frame, ()) };
        // A native thread its process redirected (adr/0002-thread-redirect.md);
        // a guest is never marked there, so at most one of the two acts.
        // SAFETY: as above; the guest hook has returned.
        unsafe { crate::process::redirect::on_user_tick(frame, ()) };
    }
    // A thread whose group is being ended returns to no user instruction.
    crate::process::exit::park_if_ending();
}

/// Serve one interrupt; true when it was the preemption tick.
fn handle(frame: &ExceptionFrame, tag: &[u8], from_user: bool) -> bool {
    let Some(taken) = entry::take_irq() else {
        return false;
    };
    let tick = is_preemption_tick(taken.line);
    serve(taken, frame, tag, from_user);
    tick
}

/// Run the handler for an acknowledged interrupt and finish it, for the IRQ
/// vectors and, with a Group 0 interrupt, the FIQ ones (fiq.rs).
pub(super) fn serve(taken: Taken, frame: &ExceptionFrame, tag: &[u8], from_user: bool) {
    let outer = entry::enter(taken);
    crate::process::accounting::bump_total(crate::process::accounting::Total::Interrupts);
    // Before the tick runs: it switches away from a thread killed elsewhere,
    // and gives way to a woken band, only on a tick that interrupted EL0.
    // The vector says which: lower-EL entries sit from 0x400 (Arm ARM,
    // vector table offsets; recalled, unverified).
    if is_preemption_tick(taken.line) {
        crate::process::accounting::set_tick_origin(from_user);
    }
    let handled = lines::serve(taken.line);
    // A handler may have finished it already; this finishes it otherwise.
    entry::complete();
    entry::leave(outer);
    if !handled {
        fatal_interrupt(tag, Some(taken.line), frame)
    }
    // After the interrupt is finished, as the tick of x86_64 does it: a teardown
    // queued by an exit is finished here, or never on this architecture.
    if is_preemption_tick(taken.line) {
        crate::process::exit::reclaim_at_tick(from_user);
    }
    if from_user {
        super::el0_return::at_el0_return();
    }
}
