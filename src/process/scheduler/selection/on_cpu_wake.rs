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

//! Which CPU to tell when a pid is queued.
//!
//! A pid that a CPU names in `OWNED` or `LEAVING` may be claimed by that CPU
//! only (see `on_cpu`). A process that sleeps in a yield keeps its CPU parked
//! on its stack, halted, with the pid still owned. Waking an arbitrary idle
//! CPU for it is a wake spent: that CPU finds the pid held and halts again,
//! and the project hears of it at its next timer tick at best. Every IPC hop
//! then costs up to a tick, and a call with a short reply deadline times out.
//!
//! So the wake goes to the project. A pid only being left is not claimable by
//! anyone until its CPU is off that stack, so nobody is woken for it here;
//! `release_leaving`, or the next switch of that CPU, wakes an idle CPU once
//! the pid becomes claimable. A pid nobody names goes to any idle CPU, as
//! before. The single-CPU image keeps the old path, which has nobody to wake.

use super::band_choice::is_background;
use super::band_scan::band_of;
use super::on_cpu::{this_cpu, LEAVING, OWNED, TRACKED};
use super::on_cpu_slots::{self, Tell};
use crate::smp::MAX_CPUS;

/// Tell the CPU that can run `pid`, which the caller has just queued.
pub(crate) fn wake_for(pid: u32) {
    if !TRACKED || pid == 0 {
        crate::smp::wake_idle_cpu();
        return;
    }
    let cpus = crate::smp::cpu_count().min(MAX_CPUS);
    match on_cpu_slots::tell(&OWNED[..cpus], &LEAVING[..cpus], this_cpu(), pid) {
        Tell::Owner(cpu) => crate::smp::send_reschedule_ipi(cpu),
        Tell::Itself | Tell::Nobody => {}
        Tell::AnyIdle => wake_idle_for(pid),
    }
}

/// This CPU has stopped naming `left`. If it is queued, it is claimable only
/// from now on, so an idle CPU is told.
pub(super) fn left_claimable(left: u32) {
    on_cpu_slots::announce(left, super::super::dispatch::is_in_run_queue, || wake_idle_for(left));
}

fn wake_idle_for(pid: u32) {
    if in_background(pid) {
        crate::smp::wake_idle_cpu_for_background();
    } else {
        crate::smp::wake_idle_cpu();
    }
}

/// Whether `pid` is background work, where that is told apart. The locks are
/// tried and never waited for, as an interrupt wakes too; a busy one reads as
/// no.
fn in_background(pid: u32) -> bool {
    if !crate::arch::BACKGROUND_ON_EFFICIENCY || !crate::smp::topology::is_hybrid() {
        return false;
    }
    let pcb = crate::process::nonos_core::PROCESS_TABLE.try_find_by_pid(pid).flatten();
    pcb.and_then(|pcb| pcb.priority.try_lock().map(|prio| is_background(band_of(*prio))))
        .unwrap_or(false)
}
