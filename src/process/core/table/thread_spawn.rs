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

//! Threads, built in two steps.

extern crate alloc;

use core::sync::atomic::Ordering;

use super::super::types::{Pid, Priority, ProcessState};
use super::build_pcb::{build_pcb, Standing};
use super::current_pid::CURRENT_PID;
use super::pid::allocate_tid;
use super::thread_end::{parent_ended, unstarted};
use super::thread_room_check::room_for_thread;
use super::thread_start::start_in_user_half;
use super::types::PROCESS_TABLE;

/// Create a schedulable thread inside the current process, running.
pub fn spawn_thread(entry: u64, stack: u64) -> Result<Pid, &'static str> {
    spawn_thread_in(CURRENT_PID.load(Ordering::Relaxed), entry, stack)
}

/// A thread in `parent_pid` rather than in the caller, running.
pub fn spawn_thread_in(parent_pid: Pid, entry: u64, stack: u64) -> Result<Pid, &'static str> {
    let tid = spawn_thread_parked(parent_pid, entry, stack)?;
    admit_thread(tid);
    Ok(tid)
}

/// A thread in `parent_pid`, built but on no run queue.
pub fn spawn_thread_parked(parent_pid: Pid, entry: u64, stack: u64) -> Result<Pid, &'static str> {
    if !start_in_user_half(entry, stack) {
        return Err("thread start outside the user half");
    }
    let parent = PROCESS_TABLE.find_by_pid(parent_pid).ok_or("no such process")?;
    room_for_thread(&parent)?;
    let tid = allocate_tid().ok_or("pid space exhausted")?;
    /*
     * A thread is its process, not a child of it: it runs in the same address
     * space, so whatever the process may do, any of its threads can already
     * have done for it. It carries the capabilities of the process. Bounded to
     * the ambient set, a std worker lost Network and every IPC call it made to
     * a network service was refused, though its sibling could make the same
     * call with the same memory.
     */
    let caps = parent.caps_bits.load(Ordering::Acquire);
    /*
     * The mmap allocator of the process, not one of its own: the thread runs on
     * the process tables, and an allocator of its own handed out ranges the
     * process already held, skipped them one attempt at a time and gave up
     * (ENOMEM) on a large request, and two threads could take the same range.
     * Held by Arc, it outlives a leader that exits before its workers.
     */
    let va = Some(alloc::sync::Arc::clone(&parent.mmap_va));
    /* A thread is in the workbench of its process, as it holds its capabilities. */
    let workbench = (parent.workbench != 0).then_some(parent.workbench);
    let standing = Standing::thread(caps, workbench, &parent);
    let pcb =
        build_pcb(tid, parent_pid, "thread", ProcessState::New, Priority::Normal, 0, standing, va)?;
    crate::process::address_space::lifecycle::inherit(&pcb, &parent);
    pcb.tgid.store(parent.tgid.load(Ordering::Relaxed), Ordering::Relaxed);
    pcb.declared_caps.store(parent.declared_caps.load(Ordering::Acquire), Ordering::Release);
    /*
     * Born stopped if its creator is stopped (`process::job`): read under the
     * the state lock of the creator, the lock a stop flags it under, and set before
     * the thread is in the table where a claim could find it. A creator not
     * yet flagged hands on a clear flag; the next walk of the stop finds the new
     * thread in the table and flags it.
     */
    {
        let _creator = parent.state.lock();
        pcb.stopped.store(parent.is_stopped(), Ordering::Release);
    }
    super::super::local_build::inherit(&pcb, &parent);
    crate::process::caps::rebind_address_space(&pcb).ok_or("boot session nonce missing")?;
    let thread = alloc::sync::Arc::clone(&pcb);
    PROCESS_TABLE.add(pcb);
    if parent_ended(&parent) {
        return Err(unstarted(tid, "process ended"));
    }
    if crate::process::caps::join_group(&thread).is_none() {
        return Err(unstarted(tid, "thread authority"));
    }
    /*
     * One of the pids of its process in the capability table: it acts on the
     * process table and keeps it open past the leader. A step below that
     * fails ends the thread, and its teardown leaves the table again.
     */
    let key = crate::capabilities::held::key_of(&thread);
    if !crate::capabilities::held::join_thread(thread.thread_group_id(), key, tid) {
        return Err(unstarted(tid, "no memory for the thread in the capability table"));
    }
    /*
     * Where the IPC calls of the thread are answered. A process has
     * `proc.<pid>` from its spawn; a thread had none, so every call it made
     * was sent and its answer lost. It goes with the thread at teardown.
     */
    if crate::ipc::nonos_inbox::register_inbox(&alloc::format!("proc.{}", tid), tid).is_err() {
        return Err(unstarted(tid, "thread reply inbox"));
    }
    /*
     * Published from here on. A step below that fails ends the thread instead
     * of returning past it: nothing claims or reaps a thread that never
     * started, so it stayed New in the table for good, holding its pid and
     * its kernel stack, once per refused MkThreadSpawn.
     */
    if crate::kernel_core::process_spawn::allocate_kernel_stack(tid).is_err() {
        return Err(unstarted(tid, "thread kernel stack"));
    }
    if crate::kernel_core::process_spawn::setup_initial_user_context(tid, entry, stack).is_err() {
        return Err(unstarted(tid, "thread user context"));
    }
    Ok(tid)
}

/// Let a parked thread run. The claim is what makes it runnable, so a
/// second call finds the thread already started and queues nothing.
pub fn admit_thread(tid: Pid) {
    if super::claim::claim_new(tid) {
        crate::sched::add_to_run_queue(tid);
    }
}
