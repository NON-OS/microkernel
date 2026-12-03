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

//! The platform's own register windows, as physical ranges, from what the
//! firmware tables and the CPU said. A BAR is only what the device reports
//! in its config space, and nothing makes a device report the truth: one
//! that names the IOAPIC, the HPET, the TPM or the ECAM window as its BAR
//! would get those pages mapped into its driver, which could then forge
//! interrupts, stop the clock, extend PCRs or write any function's config
//! space (BARs, bus master, MSI, ACS). These ranges are refused to every
//! MMIO grant beside RAM, the kernel image and the IOMMUs.
//!
//! A pure function of its inputs so `kernel_proofs` runs it on the host;
//! forbidden_platform.rs reads the inputs on the machine.

extern crate alloc;

use alloc::vec::Vec;

const PAGE: u64 = 0x1000;

/// The interrupt address range (Intel SDM vol. 3 11.11.1, AMD APM vol. 2
/// 16.7): a CPU write here is a message to a local APIC, and no device BAR
/// belongs in it. It holds the xAPIC page at its default base.
pub(crate) const INTERRUPT_WINDOW: (u64, u64) = (0xFEE0_0000, 0xFEF0_0000);

/// The TPM's locality windows, fixed by the TCG PC Client Platform TPM
/// Profile (TIS and CRB alike): five localities of 4 KiB from 0xFED40000.
pub(crate) const TPM_WINDOW: (u64, u64) = (0xFED4_0000, 0xFED4_5000);

/// One ECAM segment as MCFG gives it: the address of bus 0 even when the
/// segment starts above it, and its first and last bus.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ecam {
    pub(crate) base: u64,
    pub(crate) start_bus: u8,
    pub(crate) end_bus: u8,
}

/// What the platform said about where its own registers live.
#[derive(Debug, Default)]
pub(crate) struct Platform<'a> {
    /// IA32_APIC_BASE's page, which firmware may have moved off the default.
    pub(crate) lapic: Option<u64>,
    /// The MADT's local APIC address, which may differ from the MSR's.
    pub(crate) madt_lapic: Option<u64>,
    pub(crate) ioapics: &'a [u64],
    pub(crate) hpet: Option<u64>,
    pub(crate) ecam: &'a [Ecam],
}

fn page(base: u64) -> (u64, u64) {
    let lo = base & !(PAGE - 1);
    (lo, lo.saturating_add(PAGE))
}

/// The bytes MCFG says decode as config space for this segment's buses: one
/// MiB a bus. A segment whose buses run backwards covers its first bus only;
/// one whose window would pass the top is cut there, never dropped.
fn ecam_span(e: &Ecam) -> (u64, u64) {
    let last = e.end_bus.max(e.start_bus) as u64;
    let lo = e.base.saturating_add((e.start_bus as u64) << 20);
    let hi = e.base.saturating_add((last + 1) << 20);
    (lo, hi)
}

/// Every platform window, as half-open physical ranges. Written as plain
/// loops with no closures, so the extraction can take it as it stands.
pub(crate) fn push(p: &Platform<'_>, out: &mut Vec<(u64, u64)>) {
    out.push(INTERRUPT_WINDOW);
    out.push(TPM_WINDOW);
    if let Some(base) = p.lapic {
        out.push(page(base));
    }
    if let Some(base) = p.madt_lapic {
        out.push(page(base));
    }
    let mut i = 0;
    while i < p.ioapics.len() {
        out.push(page(p.ioapics[i]));
        i += 1;
    }
    if let Some(base) = p.hpet {
        out.push(page(base));
    }
    let mut j = 0;
    while j < p.ecam.len() {
        out.push(ecam_span(&p.ecam[j]));
        j += 1;
    }
}
