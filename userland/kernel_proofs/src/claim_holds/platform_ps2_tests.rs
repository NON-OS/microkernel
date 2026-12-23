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
//! The PS/2 keyboard the broker makes up for the i8042: the identity the
//! inventory takes for a PS/2 input device is the one the broker builds and
//! holds for the PS/2 capsule.

use super::hold_platform::*;
use super::hold_rule::Hold;
use crate::hardware::platform_ps2::{
    is_platform_ps2_keyboard, is_platform_ps2_pointer, CLASS_INPUT, PNP as INV_PNP, PNP_PS2_AUX,
    PNP_PS2_KBD,
};

const PLATFORM: &str = include_str!("../../../../src/hardware/broker/platform.rs");

#[test]
fn the_keyboard_the_inventory_names_is_the_one_the_broker_builds_and_holds() {
    assert_eq!((CLASS_INPUT, INV_PNP, PNP_PS2_KBD), (INPUT, PNP, PS2_KBD), "the broker ids");
    let held = hold_for_platform(BUS_ACPI, INPUT, 0, PNP, PS2_KBD);
    assert_eq!(held, Some(Hold::ForService(PS2_SERVICE)), "held for driver.ps2_kbd0");
    assert!(is_platform_ps2_keyboard(BUS_ACPI, INPUT, PNP, PS2_KBD));
    for line in [
        "pub(super) const PNP_VENDOR_PS2_KBD: u16 = 0x0001;",
        "pub(super) const PNP_DEVICE_PS2_KBD: u16 = 0x0303;",
        "        bus_kind: BusKind::Acpi as u8,\n        class: ids::INPUT,\n        vendor: PNP_VENDOR_PS2_KBD,",
    ] {
        assert!(PLATFORM.contains(line), "register_legacy builds the keyboard as {line:?}");
    }
}

#[test]
fn neither_the_pointer_nor_another_record_is_the_keyboard() {
    assert!(!is_platform_ps2_keyboard(BUS_ACPI, INPUT, PNP, PS2_AUX), "PNP0304 is the pointer");
    assert!(!is_platform_ps2_keyboard(1, INPUT, PNP, PS2_KBD), "a PCI record");
    assert!(!is_platform_ps2_keyboard(BUS_ACPI, SERIAL, PNP, PS2_KBD), "another class");
    assert!(!is_platform_ps2_keyboard(BUS_ACPI, INPUT, 0x8086, PS2_KBD), "another vendor");
}

#[test]
fn the_pointer_the_census_counts_is_the_aux_record_the_broker_holds() {
    assert_eq!(PNP_PS2_AUX, PS2_AUX, "the broker id");
    let held = hold_for_platform(BUS_ACPI, INPUT, 0, PNP, PS2_AUX);
    assert_eq!(held, Some(Hold::ForService(PS2_SERVICE)), "held for driver.ps2_kbd0");
    assert!(is_platform_ps2_pointer(BUS_ACPI, INPUT, PNP, PS2_AUX));
    assert!(!is_platform_ps2_pointer(BUS_ACPI, INPUT, PNP, PS2_KBD), "the keyboard is no pointer");
    assert!(PLATFORM.contains("pub(super) const PNP_DEVICE_PS2_AUX: u16 = 0x0304;"));
}
