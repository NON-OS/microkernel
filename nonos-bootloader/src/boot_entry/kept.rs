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

//! The variables the loader keeps for itself: non-volatile and for boot
//! services only, those two attributes and no other. A variable a running
//! system can write carries runtime access, so one under a name of the
//! loader with any other attributes is not taken, and is removed before the
//! value of a person is written. Pure: the firmware comes in (vars.rs).

extern crate alloc;
use alloc::vec::Vec;

/// EFI_VARIABLE_NON_VOLATILE | EFI_VARIABLE_BOOTSERVICE_ACCESS.
pub const KEPT: u32 = 0x1 | 0x2;

/// One variable of the firmware.
pub trait Variable {
    /// Its value and its attributes; None when absent or unreadable.
    fn get(&self) -> Option<(Vec<u8>, u32)>;
    fn delete(&mut self) -> bool;
    /// Write `value` with the attributes `KEPT`.
    fn set(&mut self, value: &[u8]) -> bool;
}

/// The value, when the loader wrote the variable.
pub fn taken(v: &impl Variable) -> Option<Vec<u8>> {
    v.get().filter(|(_, attributes)| *attributes == KEPT).map(|(value, _)| value)
}

/// Keep `value`. It is read back, since firmware may report a write it
/// dropped, and attributes change only on a new variable.
pub fn keep(v: &mut impl Variable, value: &[u8]) -> bool {
    if v.get().is_some_and(|(_, attributes)| attributes != KEPT) && !v.delete() {
        return false;
    }
    v.set(value) && taken(v).as_deref() == Some(value)
}
