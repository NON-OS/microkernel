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

//! Wake and reschedule IPIs: `send_reschedule_ipi` targets one online CPU,
//! and `wake_idle_cpu` wakes a single halted CPU for new work, preferring
//! P-cores on hybrid parts.

use super::cpu::{current_cpu, get_cpu};
use super::state::CPUS_ONLINE;
use super::topology::CoreKind;
use super::types::CpuState;
use crate::arch::interrupt_controller::{send_ipi, Ipi};
use core::sync::atomic::Ordering;

pub fn send_reschedule_ipi(cpu_id: usize) {
    if let Some(cpu) = get_cpu(cpu_id) {
        if cpu.is_online() {
            let _ = send_ipi(cpu.get_apic_id(), Ipi::Reschedule);
        }
    }
}

/// Hand newly runnable work to a CPU that is halted, if there is one.
///
/// One CPU, not a broadcast: waking every idle CPU for a single task has them
/// all take the run queue lock, and all but one find it empty again. The task
/// producer calls this after the queue is populated, so the woken CPU sees the
/// work when it looks. Waking nobody is not a failure; every CPU reaches the
/// scheduler on its own timer tick regardless, and the idle loop tests the run
/// queue rather than trusting the wake.
pub fn wake_idle_cpu() {
    // On a hybrid part an idle P-core is offered the work before an E-core.
    wake_one_idle(CoreKind::wake_pass);
}

/// As `wake_idle_cpu`, for work nobody waits on: an idle E-core comes first.
pub fn wake_idle_cpu_for_background() {
    wake_one_idle(CoreKind::background_pass);
}

fn wake_one_idle(pass_of: fn(CoreKind) -> usize) {
    let me = super::cpu::cpu_id();
    let passes = if super::topology::is_hybrid() { 2 } else { 1 };
    for pass in 0..passes {
        for id in 0..super::state::cpu_count() {
            if id == me || pass_of(super::topology::core_kind(id)) != pass {
                continue;
            }
            let Some(cpu) = get_cpu(id) else { continue };
            // Taken as well as read: the flag is cleared only once the halt
            // returns, so wakes in a row all went to the same CPU while the
            // others slept on until their tick.
            if cpu.is_online() && cpu.idle.swap(false, Ordering::AcqRel) {
                let _ = send_ipi(cpu.get_apic_id(), Ipi::Reschedule);
                return;
            }
        }
    }
}

pub fn handle_panic_ipi() -> ! {
    serve_last_round();
    current_cpu().set_state(CpuState::Halted);
    crate::arch::halt_loop()
}

/// The stop vector is above the shootdown vector, so a CPU with both pending
/// takes the stop first: the round is served here, or its originator would
/// wait on a CPU that is about to halt.
fn serve_last_round() {
    crate::memory::paging::manager::handle_shootdown_ipi();
}

pub fn handle_stop_ipi() -> ! {
    serve_last_round();
    let cpu = current_cpu();
    cpu.set_state(CpuState::GoingOffline);
    cpu.set_state(CpuState::Halted);
    CPUS_ONLINE.fetch_sub(1, Ordering::Release);

    crate::arch::halt_loop()
}
