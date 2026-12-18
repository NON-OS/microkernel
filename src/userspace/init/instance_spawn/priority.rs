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

//! Keep init schedulable for exactly as long as a window spawn is queued.
//!
//! `select_next_process` scans the priority bands in order and returns the
//! first band holding a ready process, with no aging. Init drops itself to
//! `Low` once boot is done, so the drain in `init_loop` only runs when no
//! ready `Normal` process exists. One capsule that retries in a bare
//! `mk_yield` loop: a bus driver whose device is absent, and every capsule
//! stacked on it: keeps `Normal` permanently occupied, and then a clicked
//! dock icon queues a spawn that init is never scheduled to perform.
//!
//! Raising init to `Normal` while the queue is non-empty puts it back in the
//! round-robin the busy capsules share, so the drain runs within one round.
//! It returns to `Low` as soon as the queue drains, so steady-state
//! scheduling is exactly what it was before the click.

use core::sync::atomic::{AtomicU32, Ordering};

use crate::interrupts::disable_interrupts_guard;
use crate::process::core::{Priority, PROCESS_TABLE};

static INIT_PID: AtomicU32 = AtomicU32::new(0);

/// Record the pid whose loop drains the queue. Called once, from init.
pub(in crate::userspace::init) fn adopt(pid: u32) {
    INIT_PID.store(pid, Ordering::Relaxed);
}

/// Lift the drain out of the band the scheduler reaches only when nothing
/// else is ready, and wake it if it is parked between passes. Called right
/// after a push, from the syscall that queued the work.
pub(in crate::userspace::init) fn raise() {
    set(Priority::Normal);
    let pid = INIT_PID.load(Ordering::Relaxed);
    if pid != 0 {
        crate::sched::wake_process(pid);
    }
}

/// Lift init for a group flagged to end (`process/core/ending.rs`), from the
/// switch path: the wake only tries the locks, as an interrupt must.
pub(crate) fn raise_for_ending() {
    set(Priority::Normal);
    let pid = INIT_PID.load(Ordering::Relaxed);
    if pid != 0 {
        let _ = crate::process::scheduler::dispatch::try_wake::try_wake_process(pid);
    }
}

/// Hand the CPU back to the capsules. Called with the queue lock held,
/// once the queue is observed empty, and never while a flagged group waits.
pub(super) fn restore() {
    if !crate::process::core::ending::unscanned() {
        set(Priority::Low);
    }
}

/*
 * The scheduler takes every ready process's priority lock from the timer
 * interrupt, so the lock is only ever held here with interrupts off: taken
 * with them on, a tick landing inside it spins forever on one CPU.
 */
pub(in crate::userspace::init) fn set(prio: Priority) {
    let pid = INIT_PID.load(Ordering::Relaxed);
    if pid == 0 {
        return;
    }
    let _irq = disable_interrupts_guard();
    if let Some(pcb) = PROCESS_TABLE.find_by_pid(pid) {
        *pcb.priority.lock() = prio;
    }
}
