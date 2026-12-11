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

//! MkTpmVendor: the manufacturer of the TPM, its four vendor-string words, its
//! vendor TPM type and its two firmware-version words, as eight big-endian
//! u32 (TPM 2.0 Part 2, 6.13: TPM_PT_MANUFACTURER through
//! TPM_PT_FIRMWARE_VERSION_2). Read only. Needs AttestRead.

use crate::syscall::{call_raw, N_MK_TPM_VENDOR};

pub const TPM_VENDOR_LEN: usize = 32;

/// The 32 bytes into `out`: 32, or a negative errno, -19 (ENODEV) when there
/// is no TPM or it would not answer.
pub fn mk_tpm_vendor(out: &mut [u8; TPM_VENDOR_LEN]) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_TPM_VENDOR, [out.as_mut_ptr() as u64, out.len() as u64, 0, 0, 0, 0]) }
}
