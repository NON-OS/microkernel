// NONOS Operating System (AGPL-3.0-or-later)
//! When a small-ID x2APIC entry counts as a copy of an xAPIC processor:
//! only when the table lists a usable type 0 processor, so a disabled or
//! reserved one does not hide it; and from which APIC ID x2APIC mode is
//! needed at all.

use super::build::{lapic, madt, x2apic};
use crate::arch::x86_64::acpi::hw::madt_cpu::needs_x2apic;
use crate::check;

fn ids(t: &[u8]) -> alloc::vec::Vec<u32> {
    check::madt(t).processors.iter().map(|p| p.apic_id).collect()
}

#[test]
fn a_disabled_xapic_processor_does_not_hide_an_x2apic_one() {
    assert_eq!(ids(&madt(4, 1, &[lapic(0, 0, 0), x2apic(1, 1, 1)])), [1]);
}

#[test]
fn a_reserved_xapic_id_does_not_hide_an_x2apic_one() {
    assert_eq!(ids(&madt(4, 1, &[lapic(0, 0xFF, 1), x2apic(1, 1, 1)])), [1]);
}

#[test]
fn x2apic_mode_is_needed_from_apic_id_255() {
    assert!(!needs_x2apic([0, 254]));
    assert!(needs_x2apic([0, 255]));
}
