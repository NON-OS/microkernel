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
//! The PS/2 keyboard the broker makes up for the i8042 (`broker::platform`):
//! no PCI function, the record's bus kind ACPI, the input class and the
//! PNP0303 identity, vendor 1 as the broker numbers PNP ids; and its aux
//! record (PNP0304), the PS/2 pointer, which the census counts as a pointer,
//! not a keyboard. Pure, so host proofs can include it by path.

use super::platform_sd::BUS_ACPI;

/// The broker's class id for an input device (`broker::class`).
pub(crate) const CLASS_INPUT: u32 = 0x0040;
/// The vendor the broker gives a PNP id.
pub(crate) const PNP: u16 = 0x0001;
/// PNP0303, the IBM enhanced keyboard, and PNP0304, the PS/2 mouse port.
pub(crate) const PNP_PS2_KBD: u16 = 0x0303;
pub(crate) const PNP_PS2_AUX: u16 = 0x0304;

pub(crate) const fn is_platform_ps2_keyboard(
    bus_kind: u8,
    class: u32,
    vendor: u16,
    device: u16,
) -> bool {
    bus_kind == BUS_ACPI && class == CLASS_INPUT && vendor == PNP && device == PNP_PS2_KBD
}

pub(crate) const fn is_platform_ps2_pointer(
    bus_kind: u8,
    class: u32,
    vendor: u16,
    device: u16,
) -> bool {
    bus_kind == BUS_ACPI && class == CLASS_INPUT && vendor == PNP && device == PNP_PS2_AUX
}
