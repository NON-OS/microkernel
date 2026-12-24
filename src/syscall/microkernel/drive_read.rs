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

//! `MkDriveRead(role, lba, user_ptr, len)`: whole sectors, at most 32 KiB,
//! of the read-only data drive of `role` (1 packages, 2 models), under that
//! the right of the role. Stateless per thread: no handle is opened, so any thread
//! of a holder may read (Tide reads from a thread of its own). ENODEV when
//! no drive has the role. The kernel checks nothing of the bytes: readers
//! check each chunk against the tree of the image.

use alloc::vec::Vec;

use super::errnos::{ERRNO_FAULT, ERRNO_INVAL, ERRNO_NODEV, ERRNO_NOMEM, ERRNO_PERM};
use crate::hardware::block_device::data_drive::rule::{Shape, MAX_READ, SECTOR};
use crate::hardware::block_device::data_drive::{read_drive, DriveError};

pub fn sys_drive_read(role: u64, lba: u64, user_ptr: u64, len: u64) -> i64 {
    let Ok(role) = u8::try_from(role) else { return ERRNO_INVAL };
    if !crate::syscall::caps::current_caps_or_default().can_drive_role(role) {
        return ERRNO_PERM;
    }
    if user_ptr == 0 || len == 0 || len > MAX_READ || !len.is_multiple_of(SECTOR) {
        return ERRNO_INVAL;
    }
    let len = len as usize;
    if crate::usercopy::validate_user_write(user_ptr, len).is_err() {
        return ERRNO_FAULT;
    }
    let mut buf = Vec::new();
    if buf.try_reserve_exact(len).is_err() {
        return ERRNO_NOMEM;
    }
    buf.resize(len, 0u8);
    match read_drive(role, lba, &mut buf) {
        Ok(()) => {}
        Err(DriveError::NoDrive) => return ERRNO_NODEV,
        Err(DriveError::Shape(Shape::Length | Shape::Range)) => return ERRNO_INVAL,
        Err(DriveError::Disk(e)) => return super::store_errno::store_errno(e),
    }
    if crate::usercopy::copy_to_user(user_ptr, &buf).is_err() {
        return ERRNO_FAULT;
    }
    len as i64
}
