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

//! The platform's register windows for forbidden_ranges.rs, read from the
//! APIC base MSR and the ACPI tables (forbidden_platform_rule.rs says why).
//! x86_64 only: elsewhere the interrupt controller and the timer are named
//! by the device tree, not by addresses a PCI device can claim as a BAR.

extern crate alloc;

use alloc::vec::Vec;

use super::forbidden_platform_rule::{self as rule, Ecam, Platform};

pub(super) fn push(out: &mut Vec<(u64, u64)>) {
    use crate::arch::x86_64::acpi as api;
    let ioapics: Vec<u64> = api::ioapics().into_iter().map(|i| i.address).collect();
    let ecam: Vec<Ecam> = api::pcie_segments()
        .into_iter()
        .map(|s| Ecam { base: s.base_address, start_bus: s.start_bus, end_bus: s.end_bus })
        .collect();
    let msr = crate::sys::apic::local::lapic_phys_base();
    let platform = Platform {
        lapic: (msr != 0).then_some(msr),
        madt_lapic: api::lapic_address(),
        ioapics: &ioapics,
        hpet: api::hpet_address(),
        ecam: &ecam,
    };
    rule::push(&platform, out);
}
