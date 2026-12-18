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

//! FIQs. On a GICv3 a Group 0 interrupt is signalled to EL1 as one, and is
//! served like an IRQ: acknowledged through ICC_IAR0_EL1, run by the handler
//! its INTID registered, and ended through ICC_EOIR0_EL1. Nothing else
//! raises an FIQ the kernel knows how to acknowledge yet, so an FIQ with no
//! GICv3 behind it stays fatal: left pending, a level FIQ would be taken
//! again at once, for ever. Apple timers and IPIs, which arrive as FIQs,
//! are sources still to be added here.

use crate::arch::aarch64::context::save_user_frame;
use crate::arch::aarch64::exceptions::frame::ExceptionFrame;
use crate::arch::aarch64::interrupt_controller::entry::{self, Fiq};

use super::fatal::fatal_interrupt;
use super::irq::serve;

/// # Safety
/// Called only by the EL1 vector entry, with `frame` the frame it just saved
/// on the stack of this CPU, live and unaliased until this returns.
#[no_mangle]
pub(crate) unsafe extern "C" fn aarch64_exc_fiq_current(frame: *mut ExceptionFrame) {
    // SAFETY: the frame the vector entry just built.
    let frame = unsafe { &*frame };
    handle(frame, b"FIQ EL1", false);
}

/// # Safety
/// Called only by the EL1 vector entry, with `frame` the frame it just saved
/// on the stack of this CPU, live and unaliased until this returns.
#[no_mangle]
pub(crate) unsafe extern "C" fn aarch64_exc_fiq_lower(frame: *mut ExceptionFrame) {
    // SAFETY: the frame the vector entry just built, restored to EL0 once
    // this returns; nothing else holds it.
    let frame = unsafe { &mut *frame };
    save_user_frame(frame);
    if handle(frame, b"FIQ EL0", true) {
        // A marked guest stops after the tick, as on the IRQ path.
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

/// Serve one FIQ; true when it was the preemption tick.
fn handle(frame: &ExceptionFrame, tag: &[u8], from_user: bool) -> bool {
    match entry::take_fiq() {
        Fiq::Taken(taken) => {
            #[cfg(feature = "nonos-proof-timer-fiq")]
            crate::arch::aarch64::timer::count_fiq_tick(taken.line);
            let tick = crate::arch::aarch64::timer::is_preemption_tick(taken.line);
            serve(taken, frame, tag, from_user);
            tick
        }
        // Withdrawn between the signal and the read, as on the IRQ path.
        Fiq::Withdrawn => false,
        Fiq::Unexplained => fatal_interrupt(tag, None, frame),
    }
}
