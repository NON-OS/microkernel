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

//! A guest thread FP/SIMD state across a signal handler (process::foreign
//! signal_fpu). The state is lazy: while the slot of the thread is enabled the
//! live registers hold it, otherwise the saved copy of the slot does, or nothing
//! yet. Each operation runs with interrupts masked, so a switch cannot save
//! or reload the slot between its steps.

use alloc::boxed::Box;

use super::context::FpSimdContext;
use super::current::with_slot;
use super::restore::restore;
use super::save::save;
use super::slot::FpSimdSlot;

/// A foreign thread signal handler, or its return, while the thread is in
/// streaming mode or has ZA on: its state cannot be kept or put back by the
/// FP/SIMD moves here, so the thread ends with SIGILL, said on the console.
fn refuse_if_sme_live(what: &[u8]) {
    if with_slot(|s| super::sme_switch::live(s)) == Some(true) {
        crate::sys::serial::Line::new()
            .str(b"[FPU] refused: ")
            .str(what)
            .str(b" with SME streaming mode or ZA live, pid=")
            .dec(u64::from(crate::process::current_pid().unwrap_or(0)))
            .str(b" signal=SIGILL")
            .end();
        crate::process::terminate_current_with_signal(crate::process::signal::SIGILL);
    }
}

/// The state of the thread as it is now, kept off the slot.
pub fn keep() -> Box<FpSimdContext> {
    refuse_if_sme_live(b"a signal handler");
    crate::arch::run_without_interrupts(|| {
        with_slot(|s| {
            if s.enabled {
                // SAFETY: the slot is enabled, so the unit is on and its
                // registers are those of this thread.
                unsafe { save(&mut s.ctx) };
                s.valid = true;
            }
            Box::new(if s.valid { s.ctx.clone() } else { FpSimdContext::zeroed() })
        })
        .unwrap_or_else(|| Box::new(FpSimdContext::zeroed()))
    })
}

/// Make `ctx` the state of the thread, live at once if the unit is on.
pub fn put(ctx: &FpSimdContext) {
    refuse_if_sme_live(b"a signal handler's return");
    crate::arch::run_without_interrupts(|| {
        with_slot(|s| put_slot(s, ctx));
    })
}

/// `put` on a given slot, whose registers are the CPU now: the boot proof
/// cleans a slot by the steps the unit of a redirect handler is cleaned by.
pub(super) fn put_slot(s: &mut FpSimdSlot, ctx: &FpSimdContext) {
    s.ctx = ctx.clone();
    s.valid = true;
    if s.enabled {
        // SAFETY: the slot is enabled, so the unit is on and its registers
        // are those of this thread; `s.ctx` is a whole context borrowed from it.
        unsafe { restore(&s.ctx) };
        s.dirty = true;
    }
}

/// A new program image in this task (a foreign exec): no SME state and
/// TPIDR2_EL0 0 from the old image, then a clean FP/SIMD unit.
pub fn fresh_image() {
    crate::arch::run_without_interrupts(|| with_slot(super::sme_tpidr2::fresh_image));
    clean();
}

/// The unit of a handler: every register zero, FPCR and FPSR zero, as a new
/// Linux thread on arm64 starts.
pub fn clean() {
    put(&FpSimdContext::zeroed());
}
