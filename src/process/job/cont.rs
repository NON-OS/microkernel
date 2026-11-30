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

//! Continuing a stopped thread group.

use super::flag::{clear_stopped, for_each_in_group};
use crate::process::core::{ProcessControlBlock, ProcessState};

/// Clear the stop flag on every member of thread group `tgid`. A member that
/// is Ready is still on the run queue and needs a CPU to claim it; one asleep
/// or blocked stays so, and runs when its own wake comes, so no wait ends
/// early. Returns how many members were stopped.
///
/// A Ready member a CPU still holds, waiting out its stop on its stack
/// (`wait_out_stop`), can be claimed by that CPU alone (`held_elsewhere`), so
/// that CPU is sent the reschedule interrupt that ends its halt. Waking some
/// other idle CPU would leave the member until the holder's next tick. A
/// member nobody holds may be claimed by any CPU, so one idle CPU is woken.
pub fn continue_group(tgid: u32) -> usize {
    let mut cleared = 0usize;
    let mut unheld = false;
    for_each_in_group(tgid, |pcb| {
        if !clear_stopped(pcb) {
            return;
        }
        cleared += 1;
        if !matches!(*pcb.state.lock(), ProcessState::Ready) {
            return;
        }
        match crate::process::scheduler::selection::cpu_holding(pcb.pid) {
            Some(cpu) if cpu != crate::smp::cpu_id() => crate::smp::send_reschedule_ipi(cpu),
            Some(_) => {}
            None => unheld = true,
        }
    });
    if unheld {
        crate::smp::wake_idle_cpu();
    }
    cleared
}

/*
 * A stopped process whose parent has ended is handed to pid 1, which has no
 * shell to continue it with; left stopped, it would never run or end. It is
 * continued as it is handed over, and runs on as any other orphan does.
 */
pub fn continue_stopped_orphan(child: &ProcessControlBlock) {
    if child.is_stopped() {
        continue_group(child.thread_group_id());
    }
}
