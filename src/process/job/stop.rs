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

//! Stopping a thread group and waiting until none of it runs.

use super::flag::{for_each_in_group, set_stopped};
use crate::process::core::ProcessState;

/// How long a stop waits for every member to leave its CPU before it
/// answers that the stop is still under way. A member leaves at its next
/// preemption point; a long stretch of kernel code that cannot be preempted
/// holds that back, and a reschedule interrupt can be lost, so the wait has
/// an end rather than trusting either.
pub const JOB_STOP_WAIT_MS: u64 = 100;

/// Between checks the caller sleeps this long, so a target on the caller's
/// own CPU is switched in, reaches a preemption point and is switched out.
const CHECK_SLICE_MS: u64 = 2;

/// A stop that did not finish within `JOB_STOP_WAIT_MS`. Every member is
/// flagged and none will be claimed again; the last ones still leave at
/// their next switch, and asking again finishes the wait.
#[derive(Debug, PartialEq, Eq)]
pub struct StopRefused;

/*
 * Stop thread group `tgid` for `caller`, which must not be in it (the
 * caller sleeps here, and a stopped caller would never wake).
 *
 * Each round walks the group from a fresh read of the table, flags every
 * member not yet flagged, and sends the reschedule interrupt to each CPU
 * still running one. It ends when a round flags nobody new and finds no
 * member Running. Walking again after members have left their CPUs is what
 * catches a thread created mid-stop by a member not yet flagged: a member
 * off its CPU creates nothing, so once every flagged member is off, a round
 * that flags nobody new is the last.
 */
pub fn stop_group(caller: u32, tgid: u32) -> Result<(), StopRefused> {
    let deadline = crate::time::timestamp_millis().saturating_add(JOB_STOP_WAIT_MS);
    loop {
        let mut flagged = 0usize;
        let mut running = 0usize;
        for_each_in_group(tgid, |pcb| {
            if set_stopped(pcb) {
                flagged += 1;
            }
            if matches!(*pcb.state.lock(), ProcessState::Running) {
                running += 1;
                nudge(pcb.pid);
            }
        });
        if running == 0 {
            if flagged == 0 {
                return Ok(());
            }
            // Nobody runs, so nobody can create a thread: walk again at once.
            // Each such round flags at least one member the last did not,
            // and a group holds finitely many.
            continue;
        }
        if crate::time::timestamp_millis() >= deadline {
            return Err(StopRefused);
        }
        let wake = crate::time::timestamp_millis().saturating_add(CHECK_SLICE_MS);
        crate::sched::sleep_until(caller, wake);
        crate::sched::yield_now();
    }
}

/// Tell the CPU running `pid` to reschedule, as a kill does
/// (`exit::stop_elsewhere`). This CPU runs the caller, which is never in
/// the group, so it is never the one to tell.
fn nudge(pid: u32) {
    let Some(cpu) = crate::process::scheduler::selection::cpu_running(pid) else {
        return;
    };
    if cpu != crate::smp::cpu_id() {
        crate::smp::send_reschedule_ipi(cpu);
    }
}
