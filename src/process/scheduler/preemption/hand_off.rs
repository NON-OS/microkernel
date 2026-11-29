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

//! The steps a preempted and a yielding process share around a switch.

use super::super::dispatch::add_to_run_queue;
use crate::process::nonos_core::{ProcessState, PROCESS_TABLE};

/// A Running `pid` becomes Ready, and a Ready one goes back on the run queue.
pub(super) fn requeue(pid: u32) {
    let runnable = if let Some(pcb) = PROCESS_TABLE.find_by_pid(pid) {
        let mut state = pcb.state.lock();
        if matches!(*state, ProcessState::Running) {
            *state = ProcessState::Ready;
        }
        matches!(*state, ProcessState::Ready)
    } else {
        false
    };
    if runnable {
        add_to_run_queue(pid);
    }
}

/// Nothing else was picked: a Ready `pid` runs on, unless job control has
/// stopped it. Returns false only for a stopped `pid`, which the caller must
/// not return into. Like `claim`, the check is made under the state lock a
/// stop sets the flag under, so a stop either lands before this, and the
/// process does not run on, or after it, and the stop waits for it to leave
/// Running at its next preemption point.
pub(super) fn run_on(pid: u32) -> bool {
    // A yield set the slice to 0; picking itself again starts a fresh one, or
    // the slice never counts down to the tick that preempts it.
    super::state::set_time_slice(super::state::DEFAULT_TIME_SLICE);
    let Some(pcb) = PROCESS_TABLE.find_by_pid(pid) else {
        return true;
    };
    let mut state = pcb.state.lock();
    if pcb.is_stopped() {
        return false;
    }
    if matches!(*state, ProcessState::Ready) {
        *state = ProcessState::Running;
    }
    true
}

/// Count a switch to `next`.
pub(super) fn count_switch(next: u32) {
    crate::process::accounting::bump(next, crate::process::accounting::Kind::Switch);
    crate::process::accounting::bump_total(crate::process::accounting::Total::Switches);
}
