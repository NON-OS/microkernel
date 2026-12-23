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

//! `start_aps`: the x86_64 AP start walk; installs the trampoline and its
//! identity map, then starts each non-boot APIC id with a never-reused CPU
//! index, counting those that come up.

use crate::smp::constants::MAX_CPUS;
use crate::smp::state::{BSP_APIC_ID, CPU_COUNT, SMP_INITIALIZED};
use crate::smp::topology;
use core::sync::atomic::Ordering;

mod one;
mod report;

pub(super) fn start_aps() -> Result<usize, &'static str> {
    ensure_smp_ready()?;

    let cpu_count = CPU_COUNT.load(Ordering::Acquire);
    if cpu_count <= 1 {
        crate::log_info!("[SMP] one processor: there are no others to start");
        return Ok(0);
    }

    let boot = super::boot_inputs::prepare()?;

    // The trampoline loads a CR3 whose low half is cleared, so it needs the
    // trampoline region identity-mapped to survive the switch to long mode.
    // Removed once the APs are up, before any userspace runs.
    super::ap_identity::install()?;

    let mut started = 0;
    // Handed out once each and never reused, unlike `started`, which does not
    // advance when an AP fails. An AP that missed its deadline was not stopped
    // and may still be walking the trampoline; reusing its number would point
    // two live CPUs at one descriptor and one per-CPU block.
    let mut next_cpu_id = 1;
    let bsp_apic = BSP_APIC_ID.load(Ordering::Acquire);
    let ap_list = topology::get_ap_list();
    let cores = crate::boot::handoff::setup().cores(usize::MAX);

    for &apic_id in &ap_list {
        if apic_id == bsp_apic {
            continue;
        }

        let cpu_id = next_cpu_id;
        if cpu_id >= cores {
            crate::log_info!("[SMP] {} cores chosen in kernel setup, rest left offline", cores);
            break;
        }
        if cpu_id >= MAX_CPUS {
            crate::log_warn!(
                "[SMP] NONOS runs at most {} processors; the others found stay off",
                MAX_CPUS
            );
            break;
        }
        next_cpu_id += 1;

        if one::start_one(cpu_id, apic_id, &boot) {
            started += 1;
        }
    }
    super::ap_identity::remove();

    /*
     * The population is not published from here. `started` counts the APs that
     * answered inside a deadline, which is not the set of APs that are running:
     * one that arrives late is alive and uncounted. Each CPU adds itself as it
     * comes up instead, which is what the aarch64 entry already does and what
     * `ipi_handler` already assumes when it decrements on the way down.
     *
     * The distinction is not cosmetic. `cpus_online()` gates two things:
     * `flush_tlb_*_smp` returns early at one CPU, and `lock_responsive` only
     * services shootdowns by hand above one. Publish 1 on a machine running 2
     * and both are switched off together, so the second CPU runs with a TLB
     * nobody invalidates and the boot looks healthy while doing it.
     */
    let online = crate::smp::cpus_online();
    report::answered(started, online);
    Ok(online.saturating_sub(1))
}

fn ensure_smp_ready() -> Result<(), &'static str> {
    SMP_INITIALIZED.load(Ordering::Acquire).then_some(()).ok_or("SMP not initialized")
}
