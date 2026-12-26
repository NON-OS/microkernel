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

//! Which record says itself how its interrupt line is driven
//! (irq/bind/intx_mode.rs): one read from a `_CRS`, never the PS/2 records
//! the kernel makes, whose line the MADT override describes.

use super::{BusKind, DeviceRecord, DEVICE_FLAG_IRQ_ACTIVE_LOW, DEVICE_FLAG_IRQ_EDGE};
use crate::proofs_2::ioapic_line_mode::line_mode::{line_mode, LineMode};

#[path = "../../../../../src/hardware/broker/irq/bind/intx_mode.rs"]
mod intx_mode;
use intx_mode::described;

fn acpi(gsi: u32, flags: u32) -> DeviceRecord {
    let bus_kind = BusKind::Acpi as u8;
    let irq_line = gsi as u8;
    DeviceRecord { bus_kind, irq_line, irq_pin: 1, irq_source: gsi, flags, ..DeviceRecord::empty() }
}

/// As `platform::register_legacy` makes the keyboard.
fn keyboard() -> DeviceRecord {
    DeviceRecord { irq_source: 0, ..acpi(1, 0) }
}

#[test]
fn a_crs_interrupt_is_sensed_as_it_says() {
    for (flags, want) in [
        (0, (true, false)),
        (DEVICE_FLAG_IRQ_EDGE, (false, false)),
        (DEVICE_FLAG_IRQ_ACTIVE_LOW, (true, true)),
        (DEVICE_FLAG_IRQ_EDGE | DEVICE_FLAG_IRQ_ACTIVE_LOW, (false, true)),
    ] {
        assert_eq!(described(&acpi(7, flags)), Some(want));
    }
}

#[test]
fn a_pci_function_and_a_record_with_no_line_describe_nothing() {
    let pci = DeviceRecord { bus_kind: BusKind::Pci as u8, ..acpi(7, 0) };
    let none = DeviceRecord { irq_pin: 0, ..acpi(7, 0) };
    assert_eq!((described(&pci), described(&none)), (None, None));
}

#[test]
fn the_ps2_keyboard_takes_the_override_of_the_firmware_or_the_isa_default() {
    let kbd = described(&keyboard());
    assert_eq!(kbd, None);
    let mode = |level, active_low| LineMode { level, active_low };
    assert_eq!(line_mode(1, None, kbd), mode(false, false), "ISA: edge, active high");
    assert_eq!(line_mode(1, Some((false, true)), kbd), mode(false, true), "edge, active low");
    assert_eq!(line_mode(1, Some((true, true)), kbd), mode(true, true), "level, active low");
}
