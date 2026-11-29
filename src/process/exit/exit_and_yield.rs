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

//! Tear the current capsule down and yield until the scheduler
//! picks another pid. Called from `MkExit`, the signal-kill default
//! action, and the CPL=3 fault handlers: every site where the
//! capsule's user address space is gone and an iretq has nowhere to
//! land.

use super::teardown::teardown;
use crate::process::current_pid;

pub fn exit_and_yield(exit_code: i32, by_signal: bool) -> ! {
    let pid = current_pid();
    if let Some(pid) = pid {
        /*
         * Named as this CPU's own before it dies, so the reaper sees a CPU
         * still on it: a process started by hand and never yet interrupted
         * is otherwise on no CPU's record.
         */
        crate::process::scheduler::selection::adopt_current(pid);
        teardown(pid, exit_code, by_signal);
        /*
         * Another CPU may hold this process's teardown (MkKill, or a fault
         * ending its group). It is not to be left until that teardown has
         * made it a zombie, or the scheduler could pick it again; the wait
         * answers shootdowns, as that teardown may need this CPU to.
         */
        while super::fault_group::alive(pid) {
            crate::smp::serve_shootdowns();
            core::hint::spin_loop();
        }
    }
    super::park::park(pid.unwrap_or(0))
}
