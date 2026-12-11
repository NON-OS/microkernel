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
use super::current::slot_mut;
use super::restore::restore;
use super::save::save;

/// The state of the thread as it is now, kept off the slot.
pub fn keep() -> Box<FpSimdContext> {
    crate::arch::run_without_interrupts(|| match slot_mut() {
        Some(s) => {
            if s.enabled {
                // SAFETY: the slot is enabled, so the unit is on and its
                // registers are those of this thread.
                unsafe { save(&mut s.ctx) };
                s.valid = true;
            }
            Box::new(if s.valid { s.ctx.clone() } else { FpSimdContext::zeroed() })
        }
        None => Box::new(FpSimdContext::zeroed()),
    })
}

/// Make `ctx` the state of the thread, live at once if the unit is on.
pub fn put(ctx: &FpSimdContext) {
    crate::arch::run_without_interrupts(|| {
        if let Some(s) = slot_mut() {
            s.ctx = ctx.clone();
            s.valid = true;
            if s.enabled {
                // SAFETY: as in `keep`: the unit is on for this thread.
                unsafe { restore(&s.ctx) };
                s.dirty = true;
            }
        }
    })
}

/// The unit of a handler: every register zero, FPCR and FPSR zero, as a new
/// Linux thread on arm64 starts.
pub fn clean() {
    put(&FpSimdContext::zeroed());
}
