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

//! `has_8042`: whether the FADT reports an i8042 PS/2 controller, true when
//! the FADT is missing so legacy machines keep it.

use crate::arch::x86_64::acpi::parser;

// True when the platform has an i8042 PS/2 controller. Defaults to true
// when the FADT is unavailable or unparsed, so the i8042 is never dropped on
// firmware whose real controller (QEMU and legacy hardware) needs it.
pub fn has_8042() -> bool {
    parser::has_8042().unwrap_or(true)
}
