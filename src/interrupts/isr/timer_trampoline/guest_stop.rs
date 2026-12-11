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

//! A tick that interrupted a guest thread, handed to the foreign layer.

use crate::process::userspace::types::UserContext;

/// A guest thread its supervisor asked to stop is parked here, running no
/// code, until it is answered. It resumes from the frame of the trampoline `ctx`,
/// which a signal answer rewrites to enter the handler, with the FPU loaded
/// from `fx`, which the same answer rewrites to the clean state of the handler.
///
/// # Safety
/// `ctx` is the 160-byte frame and `fx` the 512-byte FXSAVE area of the
/// timer trampoline, on this kernel stack and restored from on the way out.
pub(super) unsafe fn on_user_tick(ctx: *mut UserContext, fx: *mut u8) {
    let words = ctx.cast::<crate::arch::guest::TickFrame>();
    /*
     * SAFETY: the trampoline 160-byte frame, still on
     * this thread kernel stack and restored from on the way out; the 20
     * words are exactly that frame, nothing past it.
     */
    unsafe { crate::process::foreign::on_user_tick(&mut *words, fx) };
    // A native thread its process redirected (adr/0002-thread-redirect.md);
    // a guest is never marked there, so at most one of the two acts.
    // SAFETY: the same 160-byte trampoline frame on this thread kernel
    // stack and FPU area; the guest hook above has returned, so no other
    // reference to them lives.
    unsafe { crate::process::redirect::on_user_tick(&mut *words, fx) };
}
