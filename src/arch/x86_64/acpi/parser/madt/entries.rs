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

//! The MADT processor, IO-APIC, interrupt override and NMI structures,
//! each read out of its bytes and recorded in the table registry.

use super::record::record;

use super::super::state::TableRegistry;
use crate::arch::x86_64::acpi::data::*;
use crate::arch::x86_64::acpi::hw::madt_cpu::{keep_entry, processor_usable, MADT_FLAG_ENABLED};
use crate::arch::x86_64::acpi::tables::madt::*;

/// What processor entries are judged against: the MADT revision (which
/// decides whether the Online Capable bit means anything) and whether the
/// table lists any usable type 0 processor (which decides whether small-ID
/// x2APIC entries are duplicates).
#[derive(Clone, Copy)]
pub struct CpuContext {
    pub revision: u8,
    pub has_xapic_cpus: bool,
}

/// Record one processor unless it is unusable, a reserved id, a duplicate
/// x2APIC listing of an xAPIC processor, or an APIC ID already recorded.
pub(super) fn record_processor(
    registry: &mut TableRegistry,
    ctx: CpuContext,
    apic_id: u32,
    uid: u32,
    flags: u32,
    is_x2apic: bool,
) {
    if !processor_usable(flags, ctx.revision) {
        return;
    }
    if !keep_entry(apic_id, is_x2apic, ctx.has_xapic_cpus) {
        return;
    }
    if registry.data.processors.iter().any(|p| p.apic_id == apic_id) {
        return;
    }
    let enabled = flags & MADT_FLAG_ENABLED != 0;
    registry.data.processors.push(ProcessorInfo::new(apic_id, uid, is_x2apic, enabled));
}

pub(super) fn parse_local_apic(registry: &mut TableRegistry, s: &[u8], ctx: CpuContext) {
    let Some(entry) = record::<MadtLocalApic>(s) else {
        return;
    };
    record_processor(
        registry,
        ctx,
        entry.apic_id as u32,
        entry.processor_id as u32,
        entry.flags,
        false,
    );
}

pub(super) fn parse_ioapic(registry: &mut TableRegistry, s: &[u8]) {
    let Some(entry) = record::<MadtIoApic>(s) else {
        return;
    };
    registry.data.ioapics.push(IoApicInfo {
        id: entry.ioapic_id,
        address: entry.address as u64,
        gsi_base: entry.gsi_base,
    });
}

pub(super) fn parse_interrupt_override(registry: &mut TableRegistry, s: &[u8]) {
    let Some(entry) = record::<MadtInterruptOverride>(s) else {
        return;
    };
    registry.data.overrides.push(InterruptOverride {
        source_irq: entry.source,
        gsi: entry.gsi,
        polarity: entry.polarity(),
        trigger_mode: entry.trigger_mode(),
    });
}

pub(super) fn parse_local_apic_nmi(registry: &mut TableRegistry, s: &[u8]) {
    let Some(entry) = record::<MadtLocalApicNmi>(s) else {
        return;
    };
    registry.data.nmis.push(NmiConfig {
        processor_uid: if entry.processor_id == 0xFF {
            u32::MAX
        } else {
            entry.processor_id as u32
        },
        lint: entry.lint,
        flags: entry.flags,
    });
}
