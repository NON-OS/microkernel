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

//! `init_bsp`: boot CPU SMP setup run once; latches the boot APIC id,
//! configures its descriptor, detects CPUs, sets up per-CPU data and
//! registers the IPI handlers.

use crate::smp::state::{
    BSP_APIC_ID, BSP_INITIALIZING, CPU_COUNT, CPU_DESCRIPTORS, SMP_INITIALIZED,
};
use crate::smp::CpuState;
use crate::smp::{percpu, topology};
use core::sync::atomic::Ordering;

pub fn init_bsp() -> Result<(), &'static str> {
    if !claim_bsp_init() {
        wait_until_ready();
        return Ok(());
    }

    let bsp_apic = crate::arch::interrupt_controller::latch_boot_cpu_id()?;
    #[cfg(target_arch = "x86_64")]
    super::super::ap::record_boot_tsc_adjust();
    BSP_APIC_ID.store(bsp_apic, Ordering::Release);
    configure_bsp_descriptor(bsp_apic);
    // SAFETY: the boot CPU, once (claim_bsp_init), before any AP is started.
    #[cfg(target_arch = "x86_64")]
    match unsafe { crate::arch::x86_64::cpu::tsc_aux_index::enable_on_boot_cpu() } {
        Some(how) => crate::log_info!("[SMP] CPU index read from IA32_TSC_AUX by {}", how),
        None => crate::log_info!("[SMP] CPU index asked of CPUID: no RDPID or RDTSCP"),
    }
    topology::record_core_kind(0, bsp_apic);

    let cpu_count = topology::detect_cpus();
    CPU_COUNT.store(cpu_count, Ordering::Release);
    percpu::init_bsp();
    /*
     * The IPI vectors are not bound from here. On x86_64 they are gates in
     * the one IDT, installed while that table is built, which is earlier than
     * this and is the only point at which every CPU is guaranteed to load a
     * table that has them. Binding them here was the old shape, and what it
     * bound them into was a second descriptor table the kernel never loads.
     */
    crate::arch::interrupt_controller::register_ipi_handlers();

    crate::log_info!(
        "[SMP] boot processor ready (APIC ID={}); {} processors found in all",
        bsp_apic,
        cpu_count
    );

    SMP_INITIALIZED.store(true, Ordering::Release);
    Ok(())
}

fn claim_bsp_init() -> bool {
    BSP_INITIALIZING.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_ok()
}

fn wait_until_ready() {
    while !SMP_INITIALIZED.load(Ordering::Acquire) {
        core::hint::spin_loop();
    }
}

fn configure_bsp_descriptor(apic_id: u32) {
    let bsp = &CPU_DESCRIPTORS[0];
    // numa_node is already zero from the const initialiser, so nothing here
    // needs to write it.
    bsp.set_identity(0, apic_id, 0);
    bsp.set_state(CpuState::Online);
}
