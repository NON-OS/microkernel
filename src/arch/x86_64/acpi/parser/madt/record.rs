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

//! One MADT structure read out of the bytes of the table.

use core::{mem, ptr};

use crate::arch::x86_64::acpi::tables::madt::*;

/// An MADT structure the parser reads.
///
/// # Safety
/// The type is a packed struct of integers only, so any bytes of its size
/// are a valid value of it.
pub(super) unsafe trait Record: Copy {}

macro_rules! records {
    ($($t:ty),* $(,)?) => {
        // SAFETY: each type below is a repr(C, packed) MADT structure whose
        // fields are all integers or packed structs of integers.
        $(unsafe impl Record for $t {})*
    };
}

records!(
    MadtLocalApic,
    MadtIoApic,
    MadtInterruptOverride,
    MadtLocalApicNmi,
    MadtLocalApicOverride,
    MadtLocalX2Apic,
    MadtLocalX2ApicNmi,
);

/// The structure at the start of `s`, or none when `s` is too short for it.
pub(super) fn record<T: Record>(s: &[u8]) -> Option<T> {
    if s.len() < mem::size_of::<T>() {
        return None;
    }
    // SAFETY: `s` holds at least size_of::<T>() bytes (checked); T is a
    // Record, so those bytes are a valid T; read_unaligned needs no alignment.
    Some(unsafe { ptr::read_unaligned(s.as_ptr() as *const T) })
}
