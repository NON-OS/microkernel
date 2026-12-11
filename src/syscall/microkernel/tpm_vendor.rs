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

//! `MkTpmVendor(out, len) -> bytes`: the manufacturer of the TPM, vendor string,
//! vendor TPM type and firmware version (security::tpm::vendor), as eight
//! big-endian u32, 32 bytes. Read only, a TPM2_GetCapability and nothing
//! else; AttestRead, as the quote whose firmware version it repeats.
//! ERRNO_INVAL for a null buffer or one under 32 bytes; ERRNO_NODEV when
//! there is no TPM or it would not answer; ERRNO_FAULT for a buffer the
//! caller cannot be written to.

use super::errnos::{ERRNO_FAULT, ERRNO_INVAL, ERRNO_NODEV};
use crate::security::tpm::vendor::{vendor, COUNT};

pub const VENDOR_BYTES: usize = COUNT * 4;

pub fn sys_tpm_vendor(out_ptr: u64, out_len: u64) -> i64 {
    if out_ptr == 0 || (out_len as usize) < VENDOR_BYTES {
        return ERRNO_INVAL;
    }
    let Ok(words) = vendor() else {
        return ERRNO_NODEV;
    };
    let mut bytes = [0u8; VENDOR_BYTES];
    for (chunk, w) in bytes.chunks_exact_mut(4).zip(words) {
        chunk.copy_from_slice(&w.to_be_bytes());
    }
    if crate::usercopy::validate_user_write(out_ptr, VENDOR_BYTES).is_err() {
        return ERRNO_FAULT;
    }
    match crate::usercopy::write_user_bytes(out_ptr, &bytes) {
        Ok(()) => VENDOR_BYTES as i64,
        Err(_) => ERRNO_FAULT,
    }
}
