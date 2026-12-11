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

//! Delivering a redirect at a timer tick that interrupted a marked thread in
//! user mode: the interrupted context and FPU state are kept in the thread
//! slot, made when it was marked (state.rs), and the tick leaves into the
//! the handler of the process instead, with a clean FPU unit and the id of the thread as
//! its first argument. Nothing here allocates.

use super::state::{any, handler_of, with_slots};
use super::USER_VA_MAX;
use crate::arch::guest::{enter_call, fpu_clean, fpu_keep_into, fpu_keepable};
use crate::arch::guest::{tick_enter, tick_hold, TickFpu, TickFrame};

pub fn on_user_tick(frame: &mut TickFrame, fx: TickFpu) {
    if !any() || !crate::smp::preempt_enabled() {
        return;
    }
    let Some(tid) = crate::process::current_pid() else {
        return;
    };
    if !with_slots(|slots| slots.marked(tid)) {
        return;
    }
    // The process table is read before the slots are locked, never under
    // them: the exit path forgets the slot of a thread.
    let group = crate::process::with_process(tid, |p| p.thread_group_id());
    // Asked again here, not only when marked: a handler cleared since the
    // mark sends the thread nowhere, and one out of the user half (which
    // set refuses, so none is stored) is not entered either.
    let handler = group.map_or(0, handler_of);
    let tls = crate::process::with_process(tid, |p| p.get_tls_base()).unwrap_or(0);
    let held = tick_hold(frame, tls);
    let to = enter_call(handler, &held, u64::from(tid));
    let entered = with_slots(move |slots| {
        let Some(slot) = slots.take(tid) else {
            return false;
        };
        if handler == 0 || handler > USER_VA_MAX {
            slots.drop_taken();
            return false;
        }
        // A unit the kernel cannot save whole (aarch64 SME live) is not
        // redirected yet: the mark stays for a later tick.
        if !fpu_keepable() {
            // The slot exists, so marking again makes nothing.
            let _ = slots.mark(tid, || None);
            return false;
        }
        fpu_keep_into(&mut slot.fpu);
        slot.held = Some(held);
        true
    });
    if !entered {
        return;
    }
    fpu_clean();
    // SAFETY: `frame` and `fx` are the ones the way out of this tick
    // restores from, still on the kernel stack of this thread.
    unsafe { tick_enter(frame, fx, &to, tls) };
}
