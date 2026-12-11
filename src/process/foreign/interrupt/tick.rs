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

//! Stopping a marked guest thread at a timer tick that interrupted it.

use super::marks::{any, take};
use crate::arch::guest::{resume_pc, tick_enter, tick_hold, TickFpu, TickFrame};
use crate::process::foreign::frame::{ForeignFrame, NR_INTERRUPTED};
use crate::process::foreign::trap_table::{park, Answer};
use crate::process::foreign::{registry, signal_fpu, trap_frame, trap_wait};

/// Called after the tick, for a tick that interrupted user mode. `frame` is
/// the interrupted register file the way out restores, `fx` whatever FPU
/// area it reloads (arch::guest).
///
/// # Safety
/// On x86_64 `fx` is the 512-byte FXSAVE area of the timer trampoline, on
/// this kernel stack and reloaded on the way out of this tick; `frame` is
/// the register file that same way out restores.
pub unsafe fn on_user_tick(frame: &mut TickFrame, fx: TickFpu) {
    if !any() || !crate::smp::preempt_enabled() {
        return;
    }
    let Some(pid) = crate::process::current_pid() else {
        return;
    };
    if !take(pid) {
        return;
    }
    let Some(supervisor) = registry::supervisor_of(pid) else {
        return;
    };
    let held = tick_hold(frame, tls_of(pid));
    trap_frame::keep(pid, held);
    if !park(ForeignFrame::new(pid, NR_INTERRUPTED, [0; 6], resume_pc(&held))) {
        trap_frame::drop_frame(pid);
        return;
    }
    crate::sched::wake_process(supervisor);
    if let Answer::Deliver(to) = trap_wait::wait_raw(pid) {
        signal_fpu::enter_fpu(pid);
        // SAFETY: `frame` and `fx` are the ones the way out of this tick
        // restores from (the contract of this function).
        unsafe { tick_enter(frame, fx, &to, tls_of(pid)) };
    }
}

/// The thread pointer `pid` control block holds.
fn tls_of(pid: u32) -> u64 {
    crate::process::with_process(pid, |p| p.get_tls_base()).unwrap_or(0)
}
