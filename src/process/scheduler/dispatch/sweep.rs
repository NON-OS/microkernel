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

//! The tick's sweep of sleepers whose deadline has passed.

use super::sleep_table::SLEEPING_PROCESSES;
use super::try_wake::try_wake_due;
use crate::interrupts::disable_interrupts_guard;

pub fn check_sleeping_processes() {
    let _irq = disable_interrupts_guard();
    let current_time_ms = crate::time::timestamp_millis();
    let mut pids_to_wake = [(0u32, 0u64); 64];
    let mut count = 0usize;
    {
        let sleeping = SLEEPING_PROCESSES.read();
        for (&pid, &wt) in sleeping.iter() {
            if current_time_ms >= wt && count < pids_to_wake.len() {
                pids_to_wake[count] = (pid, wt);
                count += 1;
            }
        }
    }
    for &(pid, wt) in &pids_to_wake[..count] {
        /*
         * The deadline has passed, so the entry is spent once the wake is
         * made (it may already be Running via an early-return path, which
         * counts as made); leaving a stale entry behind would make this
         * sweep re-chew it every tick until the 64-slot budget is
         * exhausted. A state busy under the code this tick interrupted, or
         * on another CPU, keeps it for the next tick (sweep_step.rs).
         */
        let take = |pid| {
            SLEEPING_PROCESSES.write().remove(&pid);
        };
        let keep = |pid, wt| {
            SLEEPING_PROCESSES.write().entry(pid).or_insert(wt);
        };
        if super::sweep_step::due((pid, wt), take, try_wake_due, keep) {
            super::wait_reading::woken(pid);
        }
    }
}
