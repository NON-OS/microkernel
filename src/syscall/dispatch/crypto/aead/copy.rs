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

//! User copies for AEAD syscalls: fixed-size array and bounded vector reads
//! from user memory and result writes, returning EINVAL or EFAULT.

extern crate alloc;

use crate::syscall::dispatch::errno;
use crate::syscall::SyscallResult;
use crate::usercopy::{copy_from_user, copy_to_user, take_buffer, validate_user_read};
use alloc::vec::Vec;

pub(in crate::syscall::dispatch::crypto) fn read_array<const N: usize>(
    ptr: u64,
) -> Result<[u8; N], SyscallResult> {
    if ptr == 0 {
        return Err(errno(22));
    }
    let mut out = [0u8; N];
    if copy_from_user(ptr, &mut out).is_err() {
        // What a fault left copied in is wiped before the refusal.
        crate::crypto::secure_zero(&mut out);
        return Err(errno(14));
    }
    Ok(out)
}

pub(in crate::syscall::dispatch::crypto) fn read_vec(
    ptr: u64,
    len: u64,
    max_len: usize,
) -> Result<Vec<u8>, SyscallResult> {
    if ptr == 0 || len == 0 || len as usize > max_len {
        return Err(errno(22));
    }
    let len = len as usize;
    // The range is checked before a buffer is taken for it, and the buffer
    // is taken fallibly: one the heap cannot hold is ENOMEM.
    validate_user_read(ptr, len).map_err(|_| errno(14))?;
    let mut out = take_buffer(len).map_err(|_| errno(12))?;
    out.resize(len, 0u8);
    if copy_from_user(ptr, &mut out).is_err() {
        // What a fault left copied in is wiped before the refusal.
        crate::crypto::secure_zero(&mut out);
        return Err(errno(14));
    }
    Ok(out)
}

pub(in crate::syscall::dispatch::crypto) fn write_result(ptr: u64, bytes: &[u8]) -> SyscallResult {
    if ptr == 0 {
        return errno(22);
    }
    if copy_to_user(ptr, bytes).is_err() {
        return errno(14);
    }
    SyscallResult { value: bytes.len() as i64, capability_consumed: false }
}
