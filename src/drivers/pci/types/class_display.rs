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

//! A PCI base class code as a log line names it. Kept out of the types the
//! extraction reaches, which carry the code itself (`ClassCode::class`):
//! Aeneas does not translate a string literal in a function body.

use super::super::constants::{
    CLASS_BASE_PERIPHERAL, CLASS_BRIDGE, CLASS_COPROCESSOR, CLASS_DISPLAY, CLASS_DOCKING,
    CLASS_ENCRYPTION, CLASS_INPUT, CLASS_INTELLIGENT_IO, CLASS_MASS_STORAGE, CLASS_MEMORY,
    CLASS_MULTIMEDIA, CLASS_NETWORK, CLASS_NON_ESSENTIAL, CLASS_PROCESSING_ACCELERATOR,
    CLASS_PROCESSOR, CLASS_SATELLITE_COMM, CLASS_SERIAL_BUS, CLASS_SIGNAL_PROCESSING,
    CLASS_SIMPLE_COMM, CLASS_UNCLASSIFIED, CLASS_WIRELESS,
};

pub(crate) fn class_name(class: u8) -> &'static str {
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
