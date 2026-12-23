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
//! The PS/2 keyboard record the broker makes up is a PS/2 input device to
//! the inventory, so the census counts it as a keyboard; its pointer record
//! is not one (report_tests.rs has the report lines of both).

use super::classify_device;
use crate::hardware::broker::DeviceRecord;
use crate::inventory_ids::HardwareFamily::{InputPs2, Unknown};

fn acpi(class: u32, vendor: u16, device: u16) -> DeviceRecord {
    DeviceRecord { bus_kind: 2, class, vendor, device, ..DeviceRecord::empty() }
}

#[test]
fn the_made_up_keyboard_is_a_ps2_input_device() {
    assert_eq!(classify_device(&acpi(0x0040, 1, 0x0303)), InputPs2);
    assert_eq!(classify_device(&acpi(0x0040, 1, 0x0304)), Unknown, "the pointer is no keyboard");
    let pci = DeviceRecord { bus_kind: 1, ..acpi(0x0040, 1, 0x0303) };
    assert_eq!(classify_device(&pci), Unknown, "a PCI record of those ids");
}
