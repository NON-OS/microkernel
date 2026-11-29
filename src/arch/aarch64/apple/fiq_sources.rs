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

//! Which of an Apple core's own FIQ sources is raising a FIQ, and the
//! register values that quiet one.
//!
//! Apple's cores have no register that names the source of a FIQ. Five
//! sources can raise one, each wired to the core rather than to the AIC: the
//! fast IPI, the EL0 physical and virtual timers, the core's performance
//! counters and its cluster's uncore counters. A FIQ is served by reading
//! each source's own state, and a source that is raising one and is not
//! served raises it again at once, so a source this kernel does not use is
//! quieted rather than ignored.
//!
//! Register names and fields are those of Linux's
//! drivers/irqchip/irq-apple-aic.c and arch/arm64/include/asm/apple_m1_pmu.h;
//! the timer control fields are the Arm generic timer's CNTx_CTL_EL0. This
//! file only decides; reading and writing the registers is the caller's.

/// CNTP_CTL_EL0 and CNTV_CTL_EL0.
pub const TIMER_ENABLE: u64 = 1 << 0;
pub const TIMER_IMASK: u64 = 1 << 1;
pub const TIMER_ISTATUS: u64 = 1 << 2;

/// IMP-DEF IPI_SR_EL1 (s3_5_c15_c1_1): a fast IPI is pending; written back
/// as 1 to clear it.
pub const IPI_SR_PENDING: u64 = 1 << 0;

/// IMP-DEF PMCR0_EL1 (s3_1_c15_c0_0): where the counters' interrupt goes,
/// and whether it is raised.
pub const PMCR0_IMODE: u64 = 0b111 << 8;
pub const PMCR0_IMODE_FIQ: u64 = 4 << 8;
pub const PMCR0_IACT: u64 = 1 << 11;

/// IMP-DEF UPMCR0_EL1 (s3_7_c15_c0_4) and UPMSR_EL1 (s3_7_c15_c6_4): the
/// same for the cluster's uncore counters.
pub const UPMCR0_IMODE: u64 = 0b111 << 16;
pub const UPMCR0_IMODE_FIQ: u64 = 4 << 16;
pub const UPMSR_IACT: u64 = 1 << 0;

/// The registers a FIQ is decided from, read on the CPU that took it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Snapshot {
    /// The core has the fast IPI and uncore registers: every AIC2 and AIC3
    /// machine, and those AIC1 machines that have them. Without them neither
    /// is read.
    pub fast_ipi: bool,
    pub ipi_sr: u64,
    pub cntp_ctl: u64,
    pub cntv_ctl: u64,
    pub pmcr0: u64,
    pub upmcr0: u64,
    pub upmsr: u64,
}

/// The sources raising a FIQ. More than one can be.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Raised {
    pub fast_ipi: bool,
    pub phys_timer: bool,
    pub virt_timer: bool,
    pub core_pmc: bool,
    pub uncore_pmc: bool,
}

impl Raised {
    pub fn any(self) -> bool {
        self.fast_ipi || self.phys_timer || self.virt_timer || self.core_pmc || self.uncore_pmc
    }
}

/// A timer raises its FIQ while it is enabled, its condition is met and its
/// interrupt is not masked.
pub fn timer_firing(ctl: u64) -> bool {
    ctl & (TIMER_ENABLE | TIMER_IMASK | TIMER_ISTATUS) == TIMER_ENABLE | TIMER_ISTATUS
}

pub fn raised(s: &Snapshot) -> Raised {
    Raised {
        fast_ipi: s.fast_ipi && s.ipi_sr & IPI_SR_PENDING != 0,
        phys_timer: timer_firing(s.cntp_ctl),
        virt_timer: timer_firing(s.cntv_ctl),
        core_pmc: s.pmcr0 & (PMCR0_IMODE | PMCR0_IACT) == PMCR0_IMODE_FIQ | PMCR0_IACT,
        uncore_pmc: s.fast_ipi
            && s.upmcr0 & UPMCR0_IMODE == UPMCR0_IMODE_FIQ
            && s.upmsr & UPMSR_IACT != 0,
    }
}

/// PMCR0 with the counters' interrupt turned off and its raised bit
/// cleared; every other field kept.
pub fn pmcr0_quiet(pmcr0: u64) -> u64 {
    pmcr0 & !(PMCR0_IMODE | PMCR0_IACT)
}

/// UPMCR0 with the uncore counters' interrupt turned off.
pub fn upmcr0_quiet(upmcr0: u64) -> u64 {
    upmcr0 & !UPMCR0_IMODE
}

/// A timer control value with its interrupt masked and the rest kept.
pub fn timer_masked(ctl: u64) -> u64 {
    ctl | TIMER_IMASK
}
