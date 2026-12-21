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

//! The interrupt routing the parser records: IO-APICs, the overrides of ISA
//! interrupts, the NMI lines, the local APIC address and the legacy PICs.

use super::build::{ioapic, lapic, lapic_override, madt, nmi, other, override_, x2apic_nmi};
use crate::check;

#[test]
fn ioapics_overrides_and_nmis_are_recorded_as_written() {
    let t = madt(
        4,
        1,
        &[lapic(0, 0, 1), ioapic(2, 0xFEC0_0000, 0), override_(0, 2, 0b1111), nmi(0xFF, 5, 1)],
    );
    let d = check::madt(&t);
    assert_eq!((d.ioapics[0].id, d.ioapics[0].address, d.ioapics[0].gsi_base), (2, 0xFEC0_0000, 0));
    let o = d.overrides[0];
    assert_eq!((o.source_irq, o.gsi, o.polarity, o.trigger_mode), (0, 2, 3, 3));
    assert_eq!((d.nmis[0].processor_uid, d.nmis[0].lint, d.nmis[0].flags), (u32::MAX, 1, 5));
}

#[test]
fn the_local_apic_address_and_legacy_pics_come_from_the_header() {
    let d = check::madt(&madt(4, 1, &[]));
    assert_eq!((d.lapic_address, d.has_legacy_pics), (0xFEE0_0000, true));
    assert!(!check::madt(&madt(4, 0, &[])).has_legacy_pics);
}

#[test]
fn a_local_apic_override_replaces_the_address() {
    let d = check::madt(&madt(4, 1, &[lapic_override(0x1_0000_0000)]));
    assert_eq!(d.lapic_address, 0x1_0000_0000);
}

#[test]
fn nmi_lines_name_one_processor_or_all() {
    let d = check::madt(&madt(
        4,
        1,
        &[nmi(3, 5, 0), x2apic_nmi(0x1_0000, 4, 1), x2apic_nmi(u32::MAX, 0, 1)],
    ));
    let lines: alloc::vec::Vec<_> =
        d.nmis.iter().map(|n| (n.processor_uid, n.flags, n.lint)).collect();
    assert_eq!(lines, [(3, 5, 0), (0x1_0000, 4, 1), (u32::MAX, 0, 1)]);
}

#[test]
fn routing_structures_too_short_or_of_other_types_are_passed_over() {
    let t = madt(4, 1, &[other(1, 8), other(2, 6), other(0x7F, 12), ioapic(1, 0xFEC0_0000, 24)]);
    let d = check::madt(&t);
    assert_eq!((d.ioapics.len(), d.ioapics[0].gsi_base, d.overrides.len()), (1, 24, 0));
}
