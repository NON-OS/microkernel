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

use alloc::vec::Vec;

use crate::syscall::microkernel::errnos::{ERRNO_FAULT, ERRNO_INVAL, ERRNO_NOMEM};
use super::limits::fits;
use crate::usercopy::UsercopyError;

// Copy one artifact blob out of user memory after bounds-checking the length
// against `max` (limits.rs) and validating the user range. Returns a negative
// errno on a bad length or fault.
pub(crate) fn read_blob(ptr: u64, len: u32, max: usize) -> Result<Vec<u8>, i64> {
    let n = len as usize;
    if !fits(len, max) {
        return Err(ERRNO_INVAL);
    }
    if crate::usercopy::validate_user_read(ptr, n).is_err() {
        return Err(ERRNO_FAULT);
    }
    // The length is in bounds by now, so a size refusal is a heap that
    // cannot hold the blob.
    crate::usercopy::read_user_bytes(ptr, n).map_err(|e| match e {
        UsercopyError::SizeTooLarge => ERRNO_NOMEM,
        _ => ERRNO_FAULT,
    })
}
