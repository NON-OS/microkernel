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

//! Reading a `_CRS` ResourceTemplate: the descriptor walk, the Buffer
//! wrapper, the I2cSerialBus and GpioInt descriptors, and the touchpad
//! fields filled from them. The _CRS value is an AML Buffer, `BufferOp
//! PkgLength BufferSize <bytes>`, where `<bytes>` is a list of ACPI resource
//! descriptors ended by an EndTag (0x79). Only the large descriptors the
//! callers ask for are decoded; every field access is bounds-checked.

mod buffer;
mod descriptors;
mod touchpad;
mod walk;

pub(in crate::arch::x86_64::acpi::aml) use buffer::resource_bytes;
pub use touchpad::parse_crs;
pub(in crate::arch::x86_64::acpi::aml) use walk::{scan_large_descriptors, walk_large_descriptors};
