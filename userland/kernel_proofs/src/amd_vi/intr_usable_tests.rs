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
//! AMD interrupt remapping is put in service only when the IVRS names an
//! I/O APIC, as a unit that remaps is named with one (QEMU writes the entry
//! with intremap on). Without it every message is refused at bind, so a
//! driver falls back to its line or polls instead of waiting on a message
//! the unit drops; the rule, and where the kernel asks it.

use super::intr_usable::remap_usable;

const SRC: &str = "../../../../src/arch/x86_64/iommu/amd_vi/";

#[test]
fn remapping_needs_an_io_apic_the_ivrs_names() {
    assert!(remap_usable(1, 1));
    assert!(remap_usable(2, 1), "one named is a unit that remaps");
    assert!(!remap_usable(1, 0), "QEMU with intremap off names none");
    assert!(!remap_usable(3, 0));
    assert!(remap_usable(0, 0), "a machine with no I/O APIC has none to name");
}

#[test]
fn bring_up_decides_before_the_units_enforce() {
    let src = include_str!("../../../../src/arch/x86_64/iommu/amd_vi/bringup.rs");
    let decided = src
        .find("super::intr::set_usable(remap_usable(ioapics, named));")
        .expect("bring-up asks the rule");
    let asked =
        src.find("let (ioapics, named) = super::unnamed::named_ioapics();").expect("counts");
    let enforcing = src.find("    set_enforcing();").expect("enforcement");
    assert!(asked < decided && decided < enforcing, "{SRC}bringup.rs");
}

#[test]
fn remapping_is_the_units_in_service_and_the_rule() {
    let src = include_str!("../../../../src/arch/x86_64/iommu/amd_vi/intr/by_vector.rs");
    assert!(src.contains("super::super::units::is_enforcing() && USABLE.load(Ordering::Acquire)"));
    assert!(
        src.contains("static USABLE: AtomicBool = AtomicBool::new(false);"),
        "off until decided"
    );
    let caps = include_str!("../../../../src/arch/x86_64/iommu/backend/amd_capabilities.rs");
    assert!(caps.contains(
        "interrupt_remapping: crate::arch::x86_64::iommu::amd_vi::intr::is_remapping(),"
    ));
}

#[test]
fn the_boot_says_remapping_is_off_in_one_line() {
    let src = include_str!("../../../../src/arch/x86_64/iommu/amd_vi/init.rs");
    assert!(src.contains(
        "b\"[AMD-VI] interrupt remapping off: IVRS names no I/O APIC, so message interrupts are refused\""
    ));
    let said = src.find("serial::println(REMAP_OFF);").expect("said");
    let unnamed = src.find("super::unnamed::say_unnamed_ioapics();").expect("named lines");
    let asked = src.find("if super::intr::is_remapping() {").expect("asked");
    assert!(asked < unnamed && unnamed < said, "the unnamed lines only while remapping");
}
