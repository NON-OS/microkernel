// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

//! `finalize_teardown`: the deferred end of an exit, requeued while a spawn
//! is installing or devices remain; then releases surfaces and the address
//! space, fences broker MMIO, and drops names and the PCB.

use crate::process::core::{Pid, PROCESS_TABLE};

pub(super) fn finalize_teardown(pid: Pid) {
    let pcb = match PROCESS_TABLE.find_by_pid(pid) {
        Some(p) => p,
        None => return,
    };
    /*
     * A spawn still installing this process may yet publish names and
     * records under its pid. It stays in the table, its pid unused, until the
     * spawn has taken them back (`core/installing.rs`).
     */
    if crate::process::core::installing::is_installing(&pcb) {
        super::pending::enqueue(pid);
        return;
    }

    // Its devices first, once no CPU runs a thread of its group: tried again
    // on a later tick, before anything here is undone, never dropped.
    if !super::devices::release_if_last(pid, false, false) {
        super::pending::enqueue(pid);
        return;
    }
    // Before the tables go: what they must keep is frozen first.
    super::surfaces::give_up_if_last(pid, &pcb);
    let heir = crate::process::address_space::lifecycle::holder::holder_after(&pcb);
    crate::process::address_space::lifecycle::release(&pcb);
    crate::hardware::broker::mmio::fence::after_exit(pid, heir.map(|h| h.pid));
    /* Done at the exit already; again here for an exit that came another way. */
    release_names(pid, &pcb);
    if !super::postmortem::is_retained(pid) {
        let _ = crate::ipc::nonos_inbox::unregister_for_pid(pid);
    } else {
        /*
         * Output is kept for the parent to drain; requests and input have
         * no reader left.
         */
        let _ = crate::ipc::nonos_inbox::unregister_all_but_output(pid);
    }

    crate::syscall::microkernel::tty_table::forget(pid);
    crate::syscall::microkernel::ipc::forget_dead_server(pid);
    // Before the pid is let go: a run this thread staged goes to the drain (ADR 0004).
    crate::syscall::microkernel::capsule_load::stage::orphan(pid);
    crate::process::clear_interrupt_context(pid);
    crate::process::clear_fpu_state(pid);
    crate::process::core::init::reparent_orphans(&pcb);
    // Here and not at the zombie state: a CPU may still be charging the
    // id then, and the next owner of its slot would read that charge.
    crate::process::scheduler::preemption::proc_ticks::clear(pid);
    crate::process::accounting::clear(pid);
    /*
     * Its place in the mmap accounting, again: the teardown gave it up, but a
     * thread torn down from another CPU while inside a mapping call finishes
     * that call after, and its record took a new place under a pid that
     * then ended, charged with bytes nothing gave back: the memory a refused
     * mapping named as held by "gone". No CPU runs a thread of its group by
     * now (devices::release_if_last above), so no record comes after this.
     */
    crate::syscall::microkernel::memory::forget_unmaps(pid);
    let _ = PROCESS_TABLE.terminate_process(pid);
    // After the removal: a walk that flags a record holds the table lock the
    // removal takes, so none flags it once it is gone.
    crate::process::core::ending::forget(&pcb);
}

/*
 * The names a process answers by: its endpoints, its reply endpoint and that
 * inbox, and the slot of a terminal run. Released the moment it is a zombie, not
 * when its tables are freed: the tables wait for every CPU to leave them,
 * which can take a while on a machine with many idle CPUs, and every relaunch
 * in that wait found the names of the dead process. It collided on them
 * (EndpointCollision), was handed to the zombie as a live instance, or was
 * refused a Linux window as busy. A dead process answers nothing, so nothing
 * is lost by dropping them at once. Each step is a no-op the second time.
 */
pub(super) fn release_names(pid: Pid, pcb: &crate::process::nonos_core::ProcessControlBlock) {
    /*
     * The reply endpoint and its inbox go first, and only while this pid
     * still owns the endpoint (services/registry/reply_owner.rs): the name is
     * those of the capsule, and a relaunch that took it between this call and the
     * second one, when the tables are freed, would otherwise lose its reply
     * inbox and every answer with it. First, because the per-pid sweep below
     * would drop the endpoint and leave no record of whose the inbox was.
     */
    if let Some(reply) = *pcb.reply_inbox.read() {
        let _ = crate::services::registry::release_reply_name(reply.as_str(), pid);
    }
    let _ = crate::services::registry::unregister_endpoints_for_pid(pid);
    /*
     * The capability table of its process (capabilities::held), at the leader
     * pid: this pid leaves it, and the last to leave closes it. A leader that
     * ends before its threads leaves the table to them, as a process outlives
     * its main thread; the pid stays taken until it closes (table/pid.rs).
     */
    let group = match pcb.thread_group_id() {
        0 => pid,
        g => g,
    };
    crate::capabilities::held::leave_process(group, crate::capabilities::held::key_of(pcb), pid);
    /*
     * The slot of a terminal run is free for the next run only with both of its
     * endpoints gone, or that run would collide on them.
     */
    crate::userspace::capsule_linux::terminal_run_gone(pid);
    crate::userspace::tool_capsules::tool_run_gone(pid);
}
