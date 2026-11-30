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

//! The stop flag on one control block, and the walk over a thread group.

use crate::process::core::{ProcessControlBlock, PROCESS_TABLE};
use alloc::sync::Arc;
use core::sync::atomic::Ordering;

/// Flag `pcb` stopped, under its state lock. Returns whether it was not
/// flagged before, so a walk can tell when it has flagged every member.
pub fn set_stopped(pcb: &ProcessControlBlock) -> bool {
    let _state = pcb.state.lock();
    !pcb.stopped.swap(true, Ordering::AcqRel)
}

/// Clear `pcb`'s stop flag, under its state lock. Returns whether it was
/// flagged. Nothing is queued: a stopped thread that is Ready was never
/// taken off the run queue, so clearing the flag is all that lets a CPU
/// claim it again.
pub fn clear_stopped(pcb: &ProcessControlBlock) -> bool {
    let _state = pcb.state.lock();
    pcb.stopped.swap(false, Ordering::AcqRel)
}

/// Call `f` on every control block in thread group `tgid`, from one read of
/// the process table. A thread created after the read is not seen; `stop`
/// walks again for that reason.
pub fn for_each_in_group(tgid: u32, mut f: impl FnMut(&Arc<ProcessControlBlock>)) {
    if tgid == 0 {
        return;
    }
    for pcb in PROCESS_TABLE.get_all_processes().iter().filter(|p| p.thread_group_id() == tgid) {
        f(pcb);
    }
}
