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

//! `teardown`: ends a process once, reporting guest signal deaths to the
//! supervisor, retaining postmortem state, leaving the run queue and other
//! CPUs, ending group members, the children of a tool and Linux runs, and
//! queuing finalize.

use core::sync::atomic::Ordering;

use crate::process::core::{clear_current_if, Pid, ProcessState, CURRENT_PID, PROCESS_TABLE};
use crate::process::nonos_core::ProcessControlBlock;

pub fn teardown(pid: Pid, exit_code: i32, by_signal: bool) {
    if let Some(pcb) = PROCESS_TABLE.find_by_pid(pid) {
        end_record(&pcb, exit_code, by_signal, true);
    }
}

/// Ends the process of `pcb`; `keep` retains its output for its parent.
pub(super) fn end_record(pcb: &ProcessControlBlock, exit_code: i32, by_signal: bool, keep: bool) {
    let pid = pcb.pid;
    if matches!(*pcb.state.lock(), ProcessState::Zombie(_) | ProcessState::Terminated(_)) {
        return;
    }
    // One teardown per process: a second caller, on this CPU or another,
    // finds it claimed and leaves the work to the first.
    if pcb.teardown_claimed.swap(true, Ordering::AcqRel) {
        return;
    }

    // A guest thread ending on a signal (a fault, not its own exit) is
    // reported to its supervisor, which owns the guest; the Linux personality
    // ends the whole process, as Linux does. Only when the thread ends itself:
    // a supervisor killing its guest comes through MkKill with a different
    // current pid, and must not loop back into another notice.
    if by_signal && crate::process::current_pid() == Some(pid) {
        crate::process::foreign::note_signal_death(pid, exit_code);
    }

    // A the exit line of the launch gives a status only for the exit of the process.
    let own = (!by_signal).then_some(exit_code);
    crate::kernel_core::process_spawn::capsule_spawn::launch_trace::on_exit(pid, own);

    // Surfaces are held by the thread group, on its tables.
    super::surfaces::give_up_if_last(pid, pcb);
    let current = CURRENT_PID.load(Ordering::Acquire) == pid;

    super::end_note::note(pid, exit_code, by_signal);
    super::end_said::say(pcb, exit_code, by_signal);
    pcb.exit_code.store(exit_code, Ordering::Release);
    // Read from the record: the `tool` predicate answers false for a zombie.
    let tool = pcb.hold.tool.load(Ordering::Acquire);
    *pcb.state.lock() = ProcessState::Zombie(exit_code);
    super::fault_group::release_claims_of(pid);
    super::devices::stop_then_release(pid, current);
    super::finalize::release_names(pid, pcb);
    crate::syscall::microkernel::ipc::release_pending_replies_for_pid(pid);
    crate::syscall::microkernel::capability::forget_heard(pid);
    /*
     * Queued only once the process is a zombie. A CPU that claimed it just
     * before then checks for a zombie after naming it as its own, and the
     * release checks for such a CPU, so one of the two always sees the other.
     */
    crate::kernel_core::process_spawn::defer_kernel_stack_release(pid);
    super::reap_log::record(pid, pcb.parent_pid(), exit_code, pcb.thread_group_id() != pid);
    /*
     * The inbox of a thread carries its replies, not output a parent drains: it
     * goes now. Kept, every finished worker took a slot of the 64 and could
     * push out the stdout of a real child before its parent read it.
     */
    let group = pcb.thread_group_id();
    /*
     * The threads of a Linux guest are the personality to end: Linux lets a
     * main thread exit while the others run on. Read before the foreign row
     * goes below.
     */
    let native_leader = group == pid && crate::process::foreign::supervisor_of(pid).is_none();
    let leader = group == 0 || group == pid;
    if !keep || !crate::process::stdio_route::kept_after_end(pcb.parent_pid(), leader) {
        super::postmortem::forget_thread(pid);
    } else {
        super::postmortem::retain(pid, pcb.parent_pid());
    }
    crate::sched::remove_from_run_queue(pid);
    clear_current_if(pid);
    super::stop_elsewhere::stop_elsewhere(pid);
    super::forget::forget(pid);
    crate::process::foreign::clear(pid);
    let children = super::tool_children::list(pcb, tool);
    super::tool_children::end(pid, children);
    super::pending::enqueue(pid);
    if native_leader {
        super::group::end_members(pid, exit_code);
    }
    /*
     * A terminal runs of the Linux personality, and a run a capsule launched
     * to serve it, end with it: nothing else can read or answer them. This pid
     * is a zombie already, so the teardown of a run cannot come back for it.
     */
    crate::userspace::capsule_linux::end_runs_of(pid);
    crate::userspace::tool_capsules::end_tool_runs_of(pid);
}
