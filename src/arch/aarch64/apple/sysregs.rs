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

//! The IMP-DEF system registers behind the FIQ sources of an Apple core, and
//! the fast IPI request registers, as `fiq_sources` and `aic_layout` name
//! them. Only the AIC backend calls these, and only on a machine whose
//! device tree named an AIC: on any other core these encodings are
//! undefined and trap.
//!
//! The kernel runs at EL1. The EL2 lets of that Apple EL1 reach these registers
//! and delivers the EL1 timers' FIQs is the EL2 drop to arrange; nothing
//! here has run on Apple hardware.

use core::arch::asm;

use super::aic_layout::FastIpi;
use super::fiq_sources::{self, Snapshot};

/// Read `$reg`, an encoding this file names.
macro_rules! mrs {
    ($reg:literal) => {{
        let v: u64;
        // SAFETY: a read of a register this file documents, made only on an
        // Apple core (see the module comment), with no side effect.
        unsafe { asm!(concat!("mrs {}, ", $reg), out(reg) v, options(nomem, nostack, preserves_flags)) };
        v
    }};
}

/// Write `$reg`; the caller says what the write does.
macro_rules! msr {
    ($reg:literal, $v:expr) => {{
        let v: u64 = $v;
        // SAFETY: a write of a register this file documents, made only on an
        // Apple core; each caller states its effect, none of which touches
        // memory the compiler tracks.
        unsafe { asm!(concat!("msr ", $reg, ", {}"), in(reg) v, options(nomem, nostack, preserves_flags)) };
    }};
}

fn isb() {
    // SAFETY: a context synchronisation barrier; no memory or register is
    // changed.
    unsafe { asm!("isb", options(nostack, preserves_flags)) };
}

/// Everything a FIQ is decided from, read on the CPU that took it. The
/// kernel drives an AIC only on M1 and later, whose cores all have the fast
/// IPI and uncore counter registers.
pub fn snapshot() -> Snapshot {
    Snapshot {
        fast_ipi: true,
        ipi_sr: mrs!("s3_5_c15_c1_1"),
        cntp_ctl: mrs!("cntp_ctl_el0"),
        cntv_ctl: mrs!("cntv_ctl_el0"),
        pmcr0: mrs!("s3_1_c15_c0_0"),
        upmcr0: mrs!("s3_7_c15_c0_4"),
        upmsr: mrs!("s3_7_c15_c6_4"),
    }
}

/// Clear the pending fast IPI of this core, before the work it announced is
/// looked at: an IPI sent after this is pending again, never lost.
pub fn clear_fast_ipi() {
    msr!("s3_5_c15_c1_1", fiq_sources::IPI_SR_PENDING);
    isb();
}

/// Raise a fast IPI. The caller has published what it is for: the `dsb`
/// makes that store complete before the request can reach the other core.
pub fn send_fast_ipi(request: FastIpi) {
    // SAFETY: a barrier; no memory or register is changed.
    unsafe { asm!("dsb ish", options(nostack, preserves_flags)) };
    match request {
        FastIpi::Local(v) => msr!("s3_5_c15_c0_0", v),
        FastIpi::Global(v) => msr!("s3_5_c15_c0_1", v),
    }
    isb();
}

/// Mask the EL1 physical timer interrupt, until the tick arms it again.
pub fn mask_phys_timer() {
    msr!("cntp_ctl_el0", fiq_sources::timer_masked(mrs!("cntp_ctl_el0")));
    isb();
}

/// Mask the EL1 virtual timer interrupt, which the kernel does not use.
pub fn mask_virt_timer() {
    msr!("cntv_ctl_el0", fiq_sources::timer_masked(mrs!("cntv_ctl_el0")));
    isb();
}

/// Turn off the core and the performance of the cluster counter interrupts,
/// which the kernel does not use.
pub fn quiet_counters() {
    msr!("s3_1_c15_c0_0", fiq_sources::pmcr0_quiet(mrs!("s3_1_c15_c0_0")));
    msr!("s3_7_c15_c0_4", fiq_sources::upmcr0_quiet(mrs!("s3_7_c15_c0_4")));
    isb();
}

/// The sources of this core to a known state before it takes any FIQ: no
/// fast IPI pending, both timers masked until the tick arms the physical
/// one, the counters quiet.
pub fn reset_cpu() {
    msr!("s3_5_c15_c1_1", fiq_sources::IPI_SR_PENDING);
    msr!("cntp_ctl_el0", fiq_sources::timer_masked(mrs!("cntp_ctl_el0")));
    msr!("cntv_ctl_el0", fiq_sources::timer_masked(mrs!("cntv_ctl_el0")));
    quiet_counters();
}
