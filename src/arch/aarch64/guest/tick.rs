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

//! Stopping a guest at a timer tick that interrupted EL0: the exception
//! frame is its whole register file, and rewriting it enters a handler.

use super::SavedUser;
use crate::arch::aarch64::exceptions::frame::ExceptionFrame;

/// The frame an IRQ from EL0 leaves on the kernel stack.
pub type TickFrame = ExceptionFrame;

/// Nothing to pass: the FP/SIMD state is the lazy slot of the thread, which
/// signal_fpu has already set for the handler.
pub type TickFpu = ();

/// The register file a tick stopped. tpidr_el0 is not in it.
pub fn tick_hold(frame: &TickFrame, _tls: u64) -> SavedUser {
    super::capture::capture(frame)
}

/// Leave the tick into `to`, the context of a handler from `from_words`, with
/// `tls` in tpidr_el0. The PAC key words of the frame are the thread and stay.
///
/// # Safety
///
/// `frame` is the frame this IRQ from EL0 returns through.
pub unsafe fn tick_enter(frame: &mut TickFrame, _fx: TickFpu, to: &SavedUser, tls: u64) {
    let x = [
        &mut frame.x0,
        &mut frame.x1,
        &mut frame.x2,
        &mut frame.x3,
        &mut frame.x4,
        &mut frame.x5,
        &mut frame.x6,
        &mut frame.x7,
        &mut frame.x8,
        &mut frame.x9,
        &mut frame.x10,
        &mut frame.x11,
        &mut frame.x12,
        &mut frame.x13,
        &mut frame.x14,
        &mut frame.x15,
        &mut frame.x16,
        &mut frame.x17,
        &mut frame.x18,
        &mut frame.x19,
        &mut frame.x20,
        &mut frame.x21,
        &mut frame.x22,
        &mut frame.x23,
        &mut frame.x24,
        &mut frame.x25,
        &mut frame.x26,
        &mut frame.x27,
        &mut frame.x28,
        &mut frame.x29,
        &mut frame.x30,
    ];
    for (slot, v) in x.into_iter().zip(to.gprs.iter()) {
        *slot = *v;
    }
    frame.sp = to.sp_el0;
    frame.elr = to.elr_el1;
    frame.spsr = to.spsr_el1;
    crate::arch::aarch64::context::write_user_tls(tls);
}
