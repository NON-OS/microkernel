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

//! A push that carries no value: the field names something that happened.
//! Kept out of `PolicyField`, whose fields each hold a value the kernel
//! keeps; a bump keeps nothing but a count it alone moves.

use super::push::PolicyPushError;

/// The look of the desktop changed: moves the appearance of the clock page epoch on
/// by one (`sys::clock::page::bump_appearance`).
pub const APPEARANCE_EPOCH: u32 = 0x0006;

/// The policy store says `field_id` happened. Only the appearance epoch
/// takes one, and it moves on by one; no caller chooses where it lands.
pub fn bump(field_id: u32) -> Result<(), PolicyPushError> {
    match field_id {
        APPEARANCE_EPOCH => {
            crate::sys::clock::page::bump_appearance();
            Ok(())
        }
        _ => Err(PolicyPushError::WrongType),
    }
}
