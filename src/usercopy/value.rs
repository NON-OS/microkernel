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

//! Typed accessors over the directmap byte path.

use core::mem::{align_of, size_of, MaybeUninit};

use super::copy::{copy_from_user, copy_to_user};
use super::error::UsercopyError;
use super::value_rules::Plain;

pub fn read_user_value<T: Plain>(user_ptr: u64) -> Result<T, UsercopyError> {
    if misaligned::<T>(user_ptr) {
        return Err(UsercopyError::MisalignedAddress);
    }
    // Zeroed as bytes, not as a `T`.
    let mut value = MaybeUninit::<T>::uninit();
    // SAFETY: `value` is a MaybeUninit<T> of this frame, exactly
    // size_of::<T>() bytes, holding no value yet, so writing zeros over it
    // drops nothing and stays inside it.
    unsafe { core::ptr::write_bytes(value.as_mut_ptr() as *mut u8, 0, size_of::<T>()) };
    /*
     * SAFETY: the slice covers exactly the size_of::<T>() bytes of
     * `value`, which this frame owns and borrows nowhere else, and every
     * one of them is initialised by the write_bytes above.
     */
    let dst =
        unsafe { core::slice::from_raw_parts_mut(value.as_mut_ptr() as *mut u8, size_of::<T>()) };
    copy_from_user(user_ptr, dst)?;
    // SAFETY: every byte is initialised (zeroed, then overwritten by the
    // copy, which returned early on a fault), and T: Plain means every bit
    // pattern of its size is a valid T.
    Ok(unsafe { value.assume_init() })
}

pub fn write_user_value<T: Plain>(user_ptr: u64, value: &T) -> Result<(), UsercopyError> {
    if misaligned::<T>(user_ptr) {
        return Err(UsercopyError::MisalignedAddress);
    }
    // SAFETY: the slice covers exactly the size_of::<T>() bytes behind
    // the shared reference of the caller, only read while it lives, and T: Plain
    // has no padding, so every byte read is an initialised field byte.
    let src =
        unsafe { core::slice::from_raw_parts(value as *const T as *const u8, size_of::<T>()) };
    copy_to_user(user_ptr, src)
}

fn misaligned<T>(user_ptr: u64) -> bool {
    let align = align_of::<T>();
    align > 1 && !(user_ptr as usize).is_multiple_of(align)
}
