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

//! `preempt_current_process`: saves the FPU and register context of the
//! current process, returns at once when resumed, otherwise selects the
//! next process and switches to it.

use super::super::selection::{
    adopt_current, is_dead, release_leaving, select_next_process, switch_to_process,
};
use super::hand_off::{count_switch, requeue, run_on};
use super::save_syscall_user_rsp;
use super::state::SCHEDULER_STATS;
use core::sync::atomic::Ordering;

#[inline(never)]
pub(crate) fn preempt_current_process() {
    use crate::process::nonos_core::{current_pid, save_fpu_state};

    let curr_pid = match current_pid() {
        Some(pid) => pid,
        None => return,
    };
    adopt_current(curr_pid);

    save_fpu_state(curr_pid);
    crate::arch::keep_outgoing_user_state();
    crate::sched::Context::clear_restored_flag();
    let mut ctx = crate::sched::Context::default();
    // SAFETY: `ctx` is a live, aligned local Context, which save_to fills.
    unsafe { crate::sched::Context::save_to(&mut ctx as *mut crate::sched::Context) };
    if crate::sched::Context::was_just_restored() {
        /*
         * Resumed, possibly on another CPU: that CPU is off the stack it left.
         */
        release_leaving();
        return;
    }

    save_syscall_user_rsp(curr_pid);
    crate::process::nonos_core::save_interrupt_context(curr_pid, ctx);
    requeue(curr_pid);

    match select_next_process() {
        Some(next) if next != curr_pid => {
            SCHEDULER_STATS.context_switches.fetch_add(1, Ordering::Relaxed);
            SCHEDULER_STATS.preemptions.fetch_add(1, Ordering::Relaxed);
            count_switch(next);
            switch_to_process(next);
        }
        _ => {
            // Stopped by job control: it does not run on here.
            if !run_on(curr_pid) {
                super::yield_body::wait_out_stop(curr_pid);
            }
            // The same task again, with no switch to load what was kept.
            crate::arch::resume_own_user_state();
        }
    }
    /*
     * Killed from another CPU while it ran here, and nothing else ran
     * instead: returning would resume its user code. It waits for other work
     * the way an exiting process does, off its tables.
     */
    if is_dead(curr_pid) {
        crate::process::exit::park_dead(curr_pid);
    }
}
