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

//! `class_name` (class_display.rs) against the match that was
//! `constants::helpers::class_name`, which `ClassCode::name` and
//! `PciDevice` Display called, for every class byte.

use super::super::constants::*;
use super::class_display::class_name;

/// The old match, copied.
fn old_class_name(class: u8) -> &'static str {
    match class {
        CLASS_UNCLASSIFIED => "Unclassified",
        CLASS_MASS_STORAGE => "Mass Storage",
        CLASS_NETWORK => "Network",
        CLASS_DISPLAY => "Display",
        CLASS_MULTIMEDIA => "Multimedia",
        CLASS_MEMORY => "Memory",
        CLASS_BRIDGE => "Bridge",
        CLASS_SIMPLE_COMM => "Simple Communication",
        CLASS_BASE_PERIPHERAL => "Base Peripheral",
        CLASS_INPUT => "Input",
        CLASS_DOCKING => "Docking Station",
        CLASS_PROCESSOR => "Processor",
        CLASS_SERIAL_BUS => "Serial Bus",
        CLASS_WIRELESS => "Wireless",
        CLASS_INTELLIGENT_IO => "Intelligent I/O",
        CLASS_SATELLITE_COMM => "Satellite Communication",
        CLASS_ENCRYPTION => "Encryption",
        CLASS_SIGNAL_PROCESSING => "Signal Processing",
        CLASS_PROCESSING_ACCELERATOR => "Processing Accelerator",
        CLASS_NON_ESSENTIAL => "Non-Essential",
        CLASS_COPROCESSOR => "Coprocessor",
        _ => "Unknown",
    }
}

#[test]
fn every_class_byte_reads_as_before() {
    for class in 0..=u8::MAX {
        assert_eq!(class_name(class), old_class_name(class), "class {class:#04x}");
    }
}
