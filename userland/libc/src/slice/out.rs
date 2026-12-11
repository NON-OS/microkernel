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
//! One plain-data value the kernel writes whole, read back by value.

use super::super::syscall::call_raw;

/// A `repr(C)` type of integers and byte arrays only, for which every bit
/// pattern is a value.
///
/// # Safety
///
/// Implement it only for such a type: the kernel writes its bytes as they
/// come, so a field with invalid bit patterns (a `bool`, an enum, a
/// reference) could be left holding one.
pub unsafe trait Plain: Copy + Default {}

/// Ask call `num` to write one `T` at the address in argument `at`, every
/// other argument the `args` given; `Err` with the errno when it refuses.
pub fn out_value<T: Plain>(num: i64, mut args: [u64; 6], at: usize) -> Result<T, i64> {
    let mut out = T::default();
    if let Some(slot) = args.get_mut(at) {
        *slot = &mut out as *mut T as u64;
    }
    // SAFETY: the one pointer is to `out`, a local `T` the kernel writes at
    // most `size_of::<T>()` bytes into, and `T: Plain` makes any bytes it
    // writes a value.
    let rc = unsafe { call_raw(num, args) };
    if rc < 0 {
        Err(rc)
    } else {
        Ok(out)
    }
}
