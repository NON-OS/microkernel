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

//! MADT entries beyond xAPIC: the 64-bit LAPIC address override, x2APIC
//! processors and x2APIC NMI records.

use super::record::record;

use super::super::state::TableRegistry;
use super::entries::{record_processor, CpuContext};
use crate::arch::x86_64::acpi::data::*;
use crate::arch::x86_64::acpi::tables::madt::*;

pub(super) fn parse_lapic_override(registry: &mut TableRegistry, s: &[u8]) {
    let Some(entry) = record::<MadtLocalApicOverride>(s) else {
        return;
    };
    registry.data.lapic_address = entry.address;
}

pub(super) fn parse_x2apic(registry: &mut TableRegistry, s: &[u8], ctx: CpuContext) {
    let Some(entry) = record::<MadtLocalX2Apic>(s) else {
        return;
    };
    record_processor(registry, ctx, entry.x2apic_id, entry.processor_uid, entry.flags, true);
}

pub(super) fn parse_x2apic_nmi(registry: &mut TableRegistry, s: &[u8]) {
    let Some(entry) = record::<MadtLocalX2ApicNmi>(s) else {
        return;
    };
    registry.data.nmis.push(NmiConfig {
        processor_uid: entry.processor_uid,
        lint: entry.lint,
        flags: entry.flags,
    });
}
