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

//! The look the person chose at the menu (display/look.rs), kept for the
//! next boot. Non-volatile and boot-service only, as the other loader
//! variables are.

use uefi::table::runtime::{RuntimeServices, VariableAttributes};
use uefi::{cstr16, CStr16};

use super::vars::NONOS_VENDOR;

/// One byte: the look bits.
const LOOK: &CStr16 = cstr16!("NonosLook");

/// The look kept from the last boot; 0 when none was kept.
pub fn look(rt: &RuntimeServices) -> u8 {
    let mut buffer = [0];
    match rt.get_variable(LOOK, &NONOS_VENDOR, &mut buffer) {
        Ok(([value], _)) => *value,
        _ => 0,
    }
}

/// Keep `v` for the next boot.
pub fn write_look(rt: &RuntimeServices, v: u8) -> bool {
    let attributes = VariableAttributes::NON_VOLATILE | VariableAttributes::BOOTSERVICE_ACCESS;
    rt.set_variable(LOOK, &NONOS_VENDOR, attributes, &[v]).is_ok()
}
