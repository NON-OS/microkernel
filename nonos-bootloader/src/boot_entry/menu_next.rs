// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The request a refused boot leaves for the next one: show the menu first.
//! Non-volatile and boot-service only, as the other loader variables are.

use uefi::table::runtime::{RuntimeServices, VariableAttributes};
use uefi::{cstr16, CStr16};

use super::vars::{read, NONOS_VENDOR};

/// One byte, 1 when the last boot was refused.
const MENU_NEXT: &CStr16 = cstr16!("NonosMenuNext");

/// Whether the last boot was refused and asked for the menu first.
pub fn menu_next(rt: &RuntimeServices) -> bool {
    read(rt, MENU_NEXT, &NONOS_VENDOR).as_deref() == Some(&[1u8][..])
}

/// Ask the next boot for the menu first, or clear the request.
pub fn write_menu_next(rt: &RuntimeServices, on: bool) -> bool {
    let attributes = VariableAttributes::NON_VOLATILE | VariableAttributes::BOOTSERVICE_ACCESS;
    rt.set_variable(MENU_NEXT, &NONOS_VENDOR, attributes, &[on as u8]).is_ok()
}
