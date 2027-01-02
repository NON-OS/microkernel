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

//! `aarch64_ap_entry`: where a secondary CPU lands with the MMU on. It checks
//! the roster, installs the PAC key, per-CPU block, vectors, interrupt
//! controller and timer tick, then checks in and goes to the idle loop, which
//! takes processes. One that fails a step or comes too late is left out, and
//! the other CPUs run without it.

use crate::arch::aarch64::cpu;
use crate::arch::aarch64::exceptions::install_vbar_el1;
use crate::arch::aarch64::interrupt_controller::bring_up::bring_up_cpu;
use crate::arch::aarch64::security;
use crate::arch::aarch64::timer::{arm_on_secondary as install_preemption_tick, init_timer_cpu};

use super::left_out::drop_out;
use super::outside::{park, park_outside_roster};
use super::roster;
use super::start_record::reached;
use super::start_step::Step;
use super::state::ROLL;

#[no_mangle]
pub extern "C" fn aarch64_ap_entry(started_as: usize) -> ! {
    reached(started_as, Step::Rust);
    // A CPU the roster does not hold stops before anything below indexes a
    // per-CPU table by it.
    let Some(index) = roster::index_of(cpu::mpidr_affinity()) else {
        park_outside_roster(cpu::mpidr_affinity())
    };
    // Nor one that finds the place of another: at EL1 the id is what
    // VMPIDR_EL2 holds, and two CPUs at one index would share its per-CPU
    // block and its stack guard.
    if index != started_as {
        drop_out(started_as, "the id it reads at EL1 is that of another CPU");
    }
    // Then, in this function that never returns: every CPU signs with the
    // boot the key of CPU or none does (security::pac). The MMU is already on, from
    // `_aarch64_secondary_start`, and TCR_EL1 does not change after this, so a
    // return address signed here is authenticated where it was signed. The
    // calls above ran with EnIA clear (SCTLR_EL1 reset in start.S), so their
    // sign and authenticate were both no-ops; the boot CPU had to wait for
    // `init` to finish before installing for the same reason.
    match security::pac::secondary_key() {
        Ok(Some(key)) => security::pac::install_kernel_key!(key),
        Ok(None) => {}
        Err(reason) => drop_out(index, reason),
    }
    // The keys go into this CPU per-CPU block, so it is named first.
    cpu::percpu::install_here();
    security::pac::bind_this_cpu();
    install_vbar_el1();
    cpu::init_cpu();
    security::init_all();
    if let Err(reason) = bring_up_cpu() {
        drop_out(index, reason);
    }
    init_timer_cpu();
    if let Err(reason) = install_preemption_tick() {
        drop_out(index, reason);
    }

    reached(index, Step::Interrupts);

    // Its own descriptor, at its roster index, before it counts as online:
    // `smp::cpu_id()` answers that index, and IPIs find it by this id.
    let hw_id = cpu::cpu_affinity();
    let joined = ROLL.check_in(index, || {
        crate::smp::register_secondary(index, hw_id);
    });
    if !joined {
        crate::smp::retire_secondary(index);
        park();
    }
    // Says a line, so not inside the check-in, where the boot CPU waits for it.
    crate::smp::topology::record_core_kind(index, hw_id);
    #[cfg(feature = "nonos-trap-proof-stack-overflow")]
    if index == 1 {
        super::super::trap_proof::overflow_this_stack();
    }

    crate::smp::run_secondary(index)
}
